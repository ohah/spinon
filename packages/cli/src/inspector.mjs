import { spawn } from 'node:child_process';
import { createHash, randomBytes } from 'node:crypto';
import { once } from 'node:events';
import { mkdtempSync, rmSync } from 'node:fs';
import { createServer } from 'node:http';
import { createConnection } from 'node:net';
import { WebSocketServer } from 'ws';
import { adb, demand } from './common.mjs';

const requestLimit = 1024 * 1024;
const responseLimit = 32 * requestLimit;

export function debugScript({code,map,report}) {
  const source = JSON.parse(map);
  // 네이티브 개발 앱이 첫 행에 붙이는 주석은 번들러가 생성한 맵에 없다.
  source.mappings = ';' + source.mappings;
  const data = Buffer.from(JSON.stringify(source)).toString('base64');
  const result = code + '\n//# sourceURL=spinon:///app.js\n//# sourceMappingURL=data:application/json;base64,' + data;
  demand(Buffer.byteLength(result) <= 8388608,'BUILD','Inspector의 원본 맵 포함 한도는 8 MiB입니다.');
  if (report) {
    const file = report.files.find(entry=>entry.name==='app.js');
    file.bytes = Buffer.byteLength(result);
    file.sha256 = createHash('sha256').update(result).digest('hex');
  }
  return result;
}

function pipe(ws, device, id, path, release) {
  // Android는 앱 UID에서만 여는 파일 소켓을 쓴다. 셸의 표준 오류는 CDP에 섞지 않는다.
  const child = path ? null : spawn(adb,['-s',device.id,'shell','-T','run-as',id,'nc','-U','files/trace.txt.cdp'],
    {stdio:['pipe','pipe','ignore']});
  const input = child?.stdout ?? createConnection(path);
  const output = child?.stdin ?? input;
  let closed = false;
  function close() {
    if (closed) return;
    closed = true;
    release();
    input.destroy();
    output.destroy();
    child?.kill();
    ws.terminate();
  }
  child?.on('error',close).on('exit',close);
  for (const value of new Set([ws,input,output])) value.on('error',close).on('close',close);
  ws.on('message',(bytes,binary)=>{
    if (closed || binary) return close();
    try {
      const command = JSON.parse(bytes);
      if (!Number.isSafeInteger(command?.id) || typeof command.method !== 'string') return close();
      const line = JSON.stringify(command);
      if (Buffer.byteLength(line) > requestLimit || output.writableLength > requestLimit * 2) return close();
      output.write(line + '\n');
    } catch { close(); }
  });
  let chunks = [], size = 0;
  input.on('data',buffer=>{
    while (buffer.length && !closed) {
      const index = buffer.indexOf(10);
      const part = index === -1 ? buffer : buffer.subarray(0,index);
      size += part.length;
      if (size > responseLimit || ws.bufferedAmount > responseLimit) return close();
      chunks.push(part);
      if (index === -1) break;
      ws.send(Buffer.concat(chunks,size),{binary:false});
      size = 0;
      chunks = [];
      buffer = buffer.subarray(index+1);
    }
  });
  return close;
}

export async function inspectorServer(device,id) {
  demand(/^dev\.spinon\.preview\.p[a-f0-9]{16}$/.test(id) &&
    (device.platform === 'ios' || (device.platform === 'android' && /^emulator-\d+$/.test(device.id))),
    'DEVICE','디버거 대상 앱과 기기를 확인하세요.');
  const server = createServer((_req,res)=>res.writeHead(404).end());
  const sockets = new WebSocketServer({noServer:true,perMessageDeflate:false,maxPayload:requestLimit});
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  const host = '127.0.0.1:' + server.address().port;
  let dir, address, disconnect;
  try {
    if (device.platform === 'ios') dir = mkdtempSync('/tmp/spinon-cdp-');
  } catch (error) {
    server.close();
    throw error;
  }
  const path = dir && dir + '/cdp';
  server.on('upgrade',(req,socket,head)=>{
    const origin = req.headers.origin;
    if (!address || req.url !== address || req.headers.host !== host || disconnect ||
        req.headersDistinct.host?.length !== 1 || req.headersDistinct.origin?.length > 1 ||
        (origin !== undefined && origin !== 'devtools://devtools')) {
      return socket.destroy();
    }
    sockets.handleUpgrade(req,socket,head,ws=>{
      disconnect = pipe(ws,device,id,path,()=>{ disconnect = undefined; });
    });
  });
  function reset() {
    address = undefined;
    disconnect?.();
    if (path) rmSync(path,{force:true});
  }
  return {
    path,
    ready() {
      address ??= '/' + randomBytes(24).toString('hex');
      // 이 주소는 앱에서 JS를 실행하는 권한이다. 로그 저장소에는 전달하지 않는다.
      return {type:'inspector',url:'devtools://devtools/bundled/js_app.html?ws=' + host + address};
    },
    reset,
    close() {
      try { reset(); }
      finally {
        sockets.close();
        server.close();
        server.closeAllConnections();
        if (dir) rmSync(dir,{force:true,recursive:true});
      }
    },
  };
}
