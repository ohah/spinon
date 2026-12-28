import assert from 'node:assert/strict';
import { execFileSync,spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdirSync,readFileSync,writeFileSync } from 'node:fs';
import { join,resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { mobileInput } from './record-host.mjs';
import { adb,simctl } from '../src/common.mjs';
import { profile,openHost } from '../src/preview-format.mjs';
import { digest } from '../src/graph-files.mjs';

const [dir,android,ios,socket,prefix]=process.argv.slice(2);
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i);
assert.ok(dir && socket && prefix && process.env.SPINON_SIM_DEVICE_SET);
const root=resolve(dir);
mkdirSync(root,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const {PATH,HOME,USER,TMPDIR}=process.env;

async function until(label,fn) {
  const end=Date.now()+30000;
  do {
    const result=fn();
    if (result) return result;
    await sleep(220);
  } while (Date.now()<end);
  assert.fail(label);
}

function start(...args) {
  const child=spawn(process.execPath,[cli,...args,'--json'],{stdio:['ignore','pipe','pipe'],
    env:{...process.env,SPINON_V8_DIR:join(root,'missing')}});
  const exit=once(child,'exit');
  const messages=[];
  child.stderr.resume();
  createInterface({input:child.stdout}).on('line',line=>messages.push(JSON.parse(line)));
  return {messages,wait:(event,generation)=>until(event,()=>{
    const failure=messages.find(m=>!m.ok);
    if (failure) assert.fail(failure.error.code+' '+failure.error.message);
    const m=messages.find(m=>m.data.generation===generation && m.data.event===event);
    if (m) return m.data;
    assert.equal(child.exitCode,null);
  }),async stop(){
    child.kill('SIGINT');
    const [code]=await exit;
    assert.equal(code,0,JSON.stringify(messages.filter(m=>!m.ok)));
  }};
}

for (const [platform,id] of [['android',android],['ios',ios]]) {
  const folder=prefix+'-'+platform;
  const target=profile(platform);
  const pkg=openHost(folder,target);
  const installed=()=>platform==='android'?
    execFileSync(adb,['-s',id,'shell','pm','list','packages',pkg.id],{encoding:'utf8'}).includes(pkg.id):
    execFileSync('xcrun',[...simctl,'listapps',id],{encoding:'utf8'}).includes(pkg.id);
  for (const bundler of ['vite','rspack']) {
    assert.ok(!installed());
    const project=join(root,platform+'-'+bundler);
    execFileSync(process.execPath,[cli,'create',project,'--renderer','document']);
    const edit=body=>writeFileSync(join(project,'App.jsx'),body);
    const sample=key=>`import {useState} from 'react';
export default function App() {
  const [n,set]=useState(0)
  return <div className="page"><p>출석 기록</p><button onClick={()=>set(n+1)}>${key} {n}</button></div>
}`;
    const first=bundler==='vite'?'설치':'다른 앱';
    edit(sample(first));
    const server=start('preview-serve','--platform',platform,'--project',project,'--bundler',bundler);
    const host=mobileInput(platform,pkg.id,id,socket);
    let client,url;
    const results=[];
    const record=(stage,info)=>{
      const file=project+'-'+stage+'.png';
      host.capture(file);
      results.push({stage,...info,png:digest(readFileSync(file))});
      console.log(platform,bundler,stage);
    };
    async function show(stage,label) {
      const button=await until(stage,()=>host.observe().find(row=>row.label===label && row.role?.endsWith('Button')));
      assert.ok(button.enabled);
      record(stage,{button});
      return button.frame;
    }
    async function error(stage,generation,code,text) {
      assert.equal((await client.wait('error',generation)).code,code);
      const label=await until(stage,()=>{
        if (platform==='android') return host.observe().find(r=>r.label?.includes(text))?.label;
        const rows=JSON.parse(execFileSync(process.env.IDB||'idb',['--companion',socket,'ui','describe-all'],
          {env:{PATH,HOME,USER,TMPDIR},timeout:15000,encoding:'utf8',stdio:'pipe'}));
        if (rows.some(r=>r.role==='AXApplication' && r.AXLabel==='스피논')) return rows.find(r=>r.AXLabel?.includes(text))?.AXLabel;
      });
      assert.doesNotMatch(label,/PRIVATE|127\.0\.0\.1/);
      record(stage,{label});
    }
    try {
      ({url}=await server.wait(undefined,1));
      client=start('preview','--host',folder,'--url',url,'--platform',platform,'--device',id);
      assert.equal((await client.wait('submitted',1)).id,pkg.id);
      const {x,y,width,height}=await show('initial',first+' 0');
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
      await show('tap',first+' 1');
      edit(sample('교체'));
      await client.wait('submitted',2);
      await show('reload','교체 0');
      edit('export default function PRIVATE( {');
      await error('build',3,'BUILD','빌드 오류');
      edit(sample('복구'));
      await client.wait('submitted',4);
      await show('fixed','복구 0');
      edit("throw Error('PRIVATE');\n"+sample('금지'));
      await error('run',5,'RUNTIME','실행 오류');
      edit(sample('완료'));
      await client.wait('submitted',6);
      await show('finish','완료 0');
      assert.ok(!JSON.stringify(client.messages).includes('PRIVATE'));
    } finally {
      try { await client?.stop(); } finally { await server.stop(); }
    }
    assert.ok(!installed());
    await assert.rejects(fetch(url,{headers:{'X-Spinon-Preview':'1'}}));
    assert.deepEqual(openHost(folder,target),pkg);
    const hostInfo=JSON.parse(readFileSync(join(folder,'host.json')));
    writeFileSync(project+'.json',JSON.stringify({hostInfo,bundler,results,events:client.messages.map(m=>m.data),
      uninstalled:true,closed:true},null,2)+'\n');
  }
}
