// 전용 가상 기기와 CLI로 직접 빌드한 기본 예제에서만 실행한다.
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { createHash } from 'node:crypto';
import { once } from 'node:events';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { promisify } from 'node:util';
import { adb, devices, select } from '../src/common.mjs';
import { preview } from '../src/native.mjs';

const [path,id,socket] = process.argv.slice(2);
const dir = resolve(path);
const load = name => readFileSync(join(dir,name));
const {files,platform,bundler,mode} = JSON.parse(load('report.json'));
assert.equal(mode,'production');
assert.ok(['web','ios','android'].includes(platform));
const web = platform==='web';
assert.deepEqual(files.map(f=>f.name),web ? ['app.js','app.js.map','index.html'] : ['app.js','app.js.map']);
for (const file of files) {
  const data = load(file.name);
  assert.equal(data.length,file.bytes);
  assert.equal(createHash('sha256').update(data).digest('hex'),file.sha256);
}
const run = async(bin,args)=>(await promisify(execFile)(bin,args,{timeout:30000})).stdout.trim();
const frames = [];
async function browser() {
  const agent = (...args)=>run(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session','spinon-build-'+process.pid,...args]);
  const html=load('index.html'), code=load('app.js');
  const server=createServer((req,res)=>{
    if(req.url==='/app.js') res.writeHead(200,{'Content-Type':'text/javascript'}).end(code);
    else if(req.url==='/') res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'}).end(html);
    else res.writeHead(404).end();
  });
  try {
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    await agent('open','http://127.0.0.1:'+server.address().port+'/');
    for (let n=0;n<=3;n++) {
      const tree=await agent('snapshot','-i');
      const matches=[...tree.matchAll(/button "([^"]*)" \[ref=(e\d+)\]/g)];
      assert.equal(matches.length,1);
      const [,name,ref]=matches[0];
      const value=await agent('get','text','button');
      assert.equal(name,String(n));
      assert.equal(value,String(n));
      frames.push({value:Number(value),name});
      if(n<3) await agent('click','@'+ref);
    }
  } finally {
    server.close();
    await agent('close');
  }
}
async function mobile() {
  assert.ok(id);
  const device=select(devices(platform),id);
  const pkg=JSON.parse(load('preview.json'));
  const ios=platform==='ios';
  assert.equal(pkg.dev,false);
  assert.equal(pkg.app,ios ? 'Counter.app' : 'Counter.apk');
  const companion=(...args)=>run(process.env.IDB || 'idb',['--companion',socket,...args]);
  let screen;
  if (ios) {
    assert.ok(socket);
    const target=JSON.parse(await companion('describe','--json'));
    assert.equal(target.udid,id);
    screen=target.screen_dimensions;
  }
  const app=preview(device,dir,pkg);
  const signal=AbortSignal.timeout(45000);
  const runtime={report(){assert.fail('비개발 앱에 개발 진단이 포함됐습니다.');}};
  let last;
  try {
    app.install();
    while(frames.length<4) {
      signal.throwIfAborted();
      const frame=await app.refresh(last,signal,()=>{},runtime);
      if(!frame) { await sleep(140); continue; }
      assert.equal(frame.value,frames.length);
      if(last) {
        assert.equal(frame.pid,last.pid);
        assert.ok(frame.frame>last.frame && frame.document>last.document);
      }
      frames.push(frame);
      last=frame;
      if(frames.length===4) break;
      if (ios) {
        assert.equal(screen.width,frame.width);
        assert.equal(screen.height,frame.height);
        await companion('ui','tap',String(Math.floor(screen.width_points/2)),String(Math.floor(screen.height_points/2)));
      } else {
        await run(adb,['-s',id,'shell','input','tap',String(Math.floor(frame.width/2)),String(Math.floor(frame.height/2))]);
      }
    }
  } finally { app.stop(); }
}
await (web ? browser() : mobile());
console.log(JSON.stringify({platform,bundler,mode,files,frames}));
