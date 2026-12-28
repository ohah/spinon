// 전역의 형식과 빌드의 권한 선언만 조사한다. 장치 접근과 권한 요청은 실행하지 않는다.
import assert from 'node:assert/strict';
import { execFile,execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { mkdtempSync,readFileSync,rmSync,writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join,resolve } from 'node:path';
import { promisify } from 'node:util';
import { adb,root,sdk,simctl } from '../src/common.mjs';
import { digest } from './framework-dependencies.mjs';

const [folder,android,ios,react,vite,rspack]=process.argv.slice(2);
assert.ok(folder && react && vite && rspack && process.env.SPINON_SIM_DEVICE_SET);
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
const run=(bin,...args)=>execFileSync(bin,args,{encoding:'utf8',timeout:40000,stdio:'pipe'}).trim();
const apis=['XMLHttpRequest','requestIdleCallback','cancelIdleCallback',
  'navigator.geolocation','navigator.mediaDevices','navigator.clipboard','navigator.share','navigator.canShare'];
const probe='['+apis.map(name=>'typeof globalThis.'+name.replace('.','?.')).join(',')+']';
const summary=JSON.parse(readFileSync(join(root,'spec/internal/evidence/j18-frameworks-2026-12-28/dependencies.json')));
assert.equal(summary.rows.length,18);
const bundles=summary.rows.map(({framework,platform,bundler,files,observationSha256})=>{
  const reactApp=framework==='react';
  const group=resolve(reactApp?react:bundler==='vite'?vite:rspack);
  const label=platform+'-'+bundler;
  const dir=join(group,'builds',reactApp?label:framework+'-'+platform);
  const report=readFileSync(join(group,reactApp?'':framework,label,'result.json'));
  // 다시 설치한 앱 ID와 캡처는 달라질 수 있다. 원 실행과 바이트 재현을 구분한다.
  const {native,files:ran,framework:observed,platform:target,bundler:tool}=JSON.parse(report);
  assert.equal(observed,reactApp?undefined:framework);
  assert.equal(target,platform);
  assert.equal(tool,bundler);
  assert.deepEqual(ran,files);
  const js=readFileSync(join(dir,'app.js'),'utf8');
  assert.equal(digest(js),files[0].sha256);
  const refs={};
  for (const api of apis) {
    const pattern=api.startsWith('navigator.') ? 'navigator\\s*(?:\\?\\.|\\.)\\s*'+api.slice(10) : api;
    const count=js.match(new RegExp('\\b'+pattern+'\\b','g'))?.length;
    if (count) refs[api]=count;
  }
  const output={framework,platform,bundler,original:digest(report)===observationSha256,js:files[0].sha256,refs};
  if (platform==='android') {
    const apk=join(dir,'Spinon.apk');
    assert.equal(digest(readFileSync(apk)),native);
    const result=run(join(sdk,'build-tools','37.0.0','aapt'),'dump','permissions',apk).split('\n');
    assert.match(result.shift(),/^package: dev\.spinon\.preview\./);
    output.permissions=result;
  }
  if (platform==='ios') {
    assert.equal(digest(readFileSync(join(dir,'Spinon.app/Spinon'))),native);
    const info=JSON.parse(run('plutil','-convert','json','-o','-',join(dir,'Spinon.app/Info.plist')));
    output.usageDescriptions=Object.keys(info).filter(name=>name.endsWith('UsageDescription')).sort();
  }
  return output;
});

const session='spinon-surface-'+randomUUID();
const server=createServer((req,res)=>res.writeHead(200,{'Content-Type':'text/html'}).end('<!doctype html><title>J16</title>'));
const {PATH,HOME,USER,TMPDIR}=process.env;
const chrome=async(...args)=>(await promisify(execFile)(process.env.AGENT_BROWSER_BIN||'agent-browser',
  ['--session',session,...args],{timeout:30000,env:{PATH,HOME,USER,TMPDIR}})).stdout.trim();
let web;
try {
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  await chrome('open','http://127.0.0.1:'+server.address().port+'/');
  assert.equal(await chrome('eval','isSecureContext'),'true');
  web=JSON.parse(await chrome('eval',probe));
  assert.equal(web.length,apis.length);
} finally {
  server.close();
  await chrome('close');
}

const bin=resolve(folder), mobile=apis.map(()=>'undefined');
const temp=mkdtempSync(join(tmpdir(),'spinon-browser-'));
const remote='/data/local/tmp/'+session;
const device=(...args)=>run(adb,'-s',android,...args);
let created=false;
try {
  const input=join(temp,'probe.js');
  writeFileSync(input,'if (JSON.stringify('+probe+')!=='+JSON.stringify(JSON.stringify(mobile))+
    ') throw Error("API type mismatch")',{flag:'wx'});
  const result=run('xcrun',...simctl,'spawn',ios,join(bin,'ios-session'),'--browser-apis',input);
  assert.equal(result,'browser_apis=matched');
  device('shell','mkdir',remote);
  created=true;
  device('push',join(bin,'android-session'),input,remote+'/');
  device('shell','chmod','700',remote+'/android-session');
  assert.equal(device('shell',remote+'/android-session','--browser-apis',remote+'/probe.js'),result);
} finally {
  rmSync(temp,{recursive:true,force:true});
  if (created) device('shell','rm','-r',remote);
}
console.log(JSON.stringify({apis,web,android:mobile,ios:mobile,bundles},null,2));
