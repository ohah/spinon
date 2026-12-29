// 네트워크 응답은 임시 폴더의 검증기에만 전달한다. HTTP 완료와 검증 성공을 모두 기다린다.
import { spawn } from 'node:child_process';
import { lstat, mkdir, mkdtemp, rename, rm, rmdir } from 'node:fs/promises';
import { get as getHttp } from 'node:http';
import { get as getHttps } from 'node:https';
import { dirname, join, resolve } from 'node:path';
import { Transform } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import { demand, Diagnostic, root, run } from './common.mjs';
import { readReport, wireBudget } from './publisher.mjs';

const networkError = reason => new Diagnostic('PROJECT','OTA 전송을 완료하지 못했습니다.', {reason});

function executable() {
  const built = run('cargo',['build','--locked','-p','spinon-ota','--features','local-publisher',
    '--bin','spinon-publish','--message-format=json'],{cwd:root,timeout:180000});
  if (built.ok) {
    for (const line of built.out.split('\n')) {
      const event = JSON.parse(line);
      if (event.reason === 'compiler-artifact' && event.target.name === 'spinon-publish' && event.executable) {
        return event.executable;
      }
    }
  }
  throw new Diagnostic('TOOLCHAIN','저장소 루트의 Rust 발행 도구 빌드를 확인하세요.');
}

function response(url,signal) {
  const get = url.protocol === 'https:' ? getHttps : getHttp;
  return new Promise((resolve,reject)=>{
    const request = get(url,{agent:false,headers:{'accept-encoding':'identity'},signal},resolve);
    request.on('error',reject);
    request.on('upgrade',(_reply,socket)=>{
      socket.destroy();
      reject(networkError('HttpStatus'));
    });
  });
}

async function receive(binary,url,options,path,timeout,maxBytes) {
  const signal = AbortSignal.timeout(timeout);
  const reply = await response(url,signal).catch(error=>{
    if (signal.aborted) throw networkError('Timeout');
    throw error;
  });
  if (reply.statusCode !== 200 || reply.headers['content-range'] !== undefined ||
      !['identity',undefined].includes(reply.headers['content-encoding'])) {
    reply.destroy();
    throw networkError('HttpStatus');
  }
  const declared = Number(reply.headers['content-length']);
  if (declared > maxBytes) {
    reply.destroy();
    // 서버의 선언은 실제로 받은 길이가 아니다. 정수로 정확히 표시할 수 있을 때만 싣는다.
    const details = {reason:'Size',source:'content-length',maxWireBytes:maxBytes};
    if (Number.isSafeInteger(declared)) details.declaredBytes = declared;
    throw new Diagnostic('PROJECT','서버가 알린 OTA 본문 크기가 전송량 한도를 넘습니다.',details);
  }
  const child = spawn(binary,['unpack-stdin',String(timeout),resolve(options.config),resolve(options.base),path],
    {stdio:['pipe','pipe','ignore'],signal});
  let out = '';
  child.stdout.setEncoding('utf8').on('data',chunk=>{ out += chunk; });
  const closed = new Promise(resolve=>{
    let failed = false;
    child.on('error',()=>{ failed = true; });
    child.on('close',code=>resolve(!failed && code === 0));
  });
  let count = 0;
  const limit = new Transform({
    transform(chunk,_encoding,next) {
      count += chunk.length;
      if (count > maxBytes) {
        // 이 조각은 검증기로 보내지 않는다. 아직 도착하지 않은 본문 길이는 알 수 없다.
        return next(new Diagnostic('PROJECT','OTA 본문을 받는 중 전송량 한도를 넘었습니다.',
          {reason:'Size',source:'body',maxWireBytes:maxBytes,observedBytes:count}));
      }
      next(null,chunk);
    },
  });
  // 검증기가 실패해 입력을 일찍 닫은 경우에도 진단을 먼저 회수한다.
  const error = await pipeline(reply,limit,child.stdin,{signal}).then(()=>null,reason=>reason);
  const ok = await closed;
  if (signal.aborted) throw networkError('Timeout');
  if (error instanceof Diagnostic) throw error;
  if (!ok && out) return readReport({ok,out});
  if (error || !reply.complete) throw networkError('Interrupted');
  const report = readReport({ok,out});
  if (report.wireBytes !== count) throw networkError('Size');
  return report;
}

export async function pullUrl(options) {
  demand(['config','base','out','url'].every(key=>options[key]?.trim()),'USAGE',
    'pull-url에는 --config, --base, --url, --out 옵션이 필요합니다.');
  const maxBytes = wireBudget(options);
  const timeout = options['timeout-ms'] ?? '30000';
  demand(/^[1-9]\d{0,5}$/.test(timeout) && Number(timeout)<=300000,'USAGE','제한 시간은 1~300000밀리초입니다.');
  let url;
  try { url = new URL(options.url); } catch {}
  demand(url && !url.username && !url.password && !url.hash && (url.protocol === 'https:' ||
    (url.protocol === 'http:' && ['127.0.0.1','[::1]'].includes(url.hostname))),
    'USAGE','인증 정보와 조각이 없는 HTTPS 주소 또는 로컬 루프백 HTTP 주소를 지정하세요.');
  const out = resolve(options.out);
  let scratch;
  try {
    // 끊어진 링크도 기존 경로다. 경합은 수신 뒤의 mkdir에서 다시 확인한다.
    const existing = await lstat(out).catch(error=>{
      if (error.code !== 'ENOENT') throw error;
    });
    if (existing) throw networkError('TransportOrStorage');
    const binary = executable();
    scratch = await mkdtemp(join(dirname(out),'.spinon-download-'));
    const path = join(scratch,'graph');
    const report = await receive(binary,url,options,path,Number(timeout),maxBytes);
    // 대상이 이미 있으면 빈 디렉터리라도 교체하지 않는다.
    await mkdir(out,{mode:0o700});
    try { await rename(path,out); }
    catch (error) { await rmdir(out).catch(()=>{}); throw error; }
    return report;
  } catch (error) {
    if (error instanceof Diagnostic) throw error;
    throw networkError('TransportOrStorage');
  } finally {
    if (scratch) await rm(scratch,{force:true,recursive:true});
  }
}
