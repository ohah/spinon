// --chrome일 때만 실제 CLI로 웹 앱을 빌드하고 전용 Chrome에서 실행한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as wait} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';

const live=process.argv.includes('--chrome');
const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
const chrome=(...args)=>execFileSync(bin,args,{encoding:'utf8',timeout:30000});
const sessions=()=>JSON.parse(chrome('session','list','--json')).data.sessions;
const saved=JSON.parse(readFileSync(new URL(
  '../../../spec/internal/evidence/j16-browser-apis-2026-12-28/observations.json',import.meta.url)));

function recorder(mode,other){
  return `#!${process.execPath}
const {execFileSync}=require('node:child_process');
const {appendFileSync,existsSync,readFileSync,unlinkSync,writeFileSync}=require('node:fs');
const args=process.argv.slice(2), [flag,name,action]=args;
const live=${live},mode=${JSON.stringify(mode)},other=${JSON.stringify(other)};
const log=row=>appendFileSync('log',JSON.stringify(row)+'\\n');
const run=()=>execFileSync(${JSON.stringify(bin)},args,{encoding:'utf8',timeout:30000,env:{...process.env,PATH:${JSON.stringify(process.env.PATH)}}});
if(flag==='session'){
  if(args.join(' ')!=='session list --json')process.exit(2);
  const sessions=live?JSON.parse(run()).data.sessions:other.slice();
  if(!live&&existsSync('owned'))sessions.push(readFileSync('owned','utf8'));
  log(['list',sessions]);
  console.log(JSON.stringify({success:true,data:{sessions}}));
  process.exit(0);
}
if(flag!=='--session'||other.includes(name)||!/^(state|spinon-test|spinon-surface|spinon-host)-([a-f0-9-]+|sync_[0-9a-f]+)$/.test(name))process.exit(3);
if(action==='open'){
  if(existsSync('owned')||new URL(args[3]).hostname!=='127.0.0.1')process.exit(4);
  writeFileSync('owned',name);
}else if(readFileSync('owned','utf8')!==name)process.exit(5);
log([action,name]);
let output=live?run():'';
if(action===mode&&!existsSync('ready')){
  writeFileSync('ready',name);
  for(let n=0;n<1500&&!existsSync('release');n++)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
  if(!existsSync('release'))process.exit(6);
}
if(action==='close')unlinkSync('owned');
log(['done',action,name]);
if(mode==='open-error'&&action==='open')throw Error('opening failed');
if(!live&&action==='eval')output=args[3]==='isSecureContext'?'true':JSON.stringify(${JSON.stringify(saved.web)});
process.stdout.write(output);`;
}

async function exercise(t,entry,mode,signal){
  const cwd=mkdtempSync(join(tmpdir(),'spinon-local-web-'));
  const file=name=>join(cwd,name);
  const has=name=>existsSync(file(name));
  const read=name=>readFileSync(file(name),'utf8');
  const rows=()=>has('log')?read('log').trim().split('\n').map(line=>JSON.parse(line)):[];
  const other=live?sessions():['default','state-existing'];
  const api=entry==='apis';
  if(api){
    const module=new URL('../scripts/browser-api-reference.mjs',import.meta.url).href;
    writeFileSync(file('run.mjs'),`import {apis,webTypes} from '${module}';
      import {writeFileSync} from 'node:fs';
      writeFileSync('types',JSON.stringify({apis,web:await webTypes()}));`);
  }else{
    mkdirSync(file('src'));
    mkdirSync(file('scripts'));
    copyFileSync(new URL('../scripts/check-'+entry+'.mjs',import.meta.url),file('scripts/run.mjs'));
    writeFileSync(file('run.mjs'),"import './scripts/run.mjs';");
    for(const name of ['examples','scripts/record-host.mjs','src/common.mjs','src/graph-files.mjs','scripts/browser-session.mjs','scripts/integrated-project.mjs']){
      const source=fileURLToPath(new URL('../'+name,import.meta.url));
      if(existsSync(source))symlinkSync(source,file(name));
    }
    // 웹 결과까지만 관찰한다. 모바일 경계에서는 빌드나 장치 호출을 시작하지 않는다.
    writeFileSync(file('src/main.mjs'),`import {writeFileSync} from 'node:fs';
      if(process.argv[process.argv.indexOf('--platform')+1]!=='web'){
        writeFileSync('mobile','');process.exit(70);
      }
      if(${live})await import(${JSON.stringify(new URL('../src/main.mjs',import.meta.url).href)});
      else console.log(JSON.stringify({data:{files:[],bundler:'vite'}}));`);
  }
  writeFileSync(file('agent-browser'),recorder(mode,other),{mode:0o700});
  const child=spawn(process.execPath,['run.mjs','out','emulator-5574','11111111-1111-1111-1111-111111111111','unused','vite',...(entry==='integrated'?['react']:[])],{
    cwd,env:{...process.env,PATH:cwd+':'+process.env.PATH,AGENT_BROWSER_BIN:file('agent-browser'),SPINON_SIM_DEVICE_SET:cwd}});
  const done=once(child,'exit');
  let stderr='';
  child.stderr.on('data',data=>stderr+=data);
  const alive=()=>child.exitCode===null&&child.signalCode===null;
  t.after(async()=>{
    if(!has('release'))writeFileSync(file('release'),'');
    if(alive())child.kill('SIGTERM');
    await done;
    if(live){
      for(const [a,id] of rows())if(a==='open'&&!other.includes(id)&&sessions().includes(id)){
        chrome('--session',id,'close');
        assert.ok(!sessions().includes(id));
      }
    }
    rmSync(cwd,{force:true,recursive:true});
  });
  if(signal){
    for(let n=0;n<1200&&alive()&&!has('ready');n++)await wait(25);
    assert.ok(has('ready'),stderr);
    assert.ok(child.kill(signal));
    await wait(100);
    writeFileSync(file('release'),'');
  }
  const [code,reason]=await done;
  const log=rows(), names=log.filter(([a])=>a==='open').map(row=>row[1]);
  const remaining=live?names.filter(name=>sessions().includes(name)):has('owned')?[read('owned')]:[];
  const actions=log.filter(([a])=>!['list','done'].includes(a));
  console.log(JSON.stringify({entry,mode,code,reason,actions:actions.map(row=>row[0]),remaining:remaining.length,reachedMobileBoundary:has('mobile')}));
  assert.equal(names.length,1,stderr);
  assert.deepEqual(remaining,[]);
  const [name]=names;
  assert.ok(actions.every(row=>row[1]===name));
  assert.equal(actions.filter(row=>row[0]==='close').length,1);
  assert.equal(actions.at(-1)[0],'close');
  const end=log.findIndex(([a,b])=>a==='done'&&b==='close');
  assert.ok(end>0&&log.slice(end+1).some(([a,list])=>a==='list'&&!list.includes(name)));
  if(signal){
    assert.deepEqual([code,reason],[null,signal],stderr);
    const i=log.findIndex(([a,b])=>a==='done'&&b===mode);
    assert.ok(i>0&&log[i+1][0]==='close');
    assert.ok(!has('types')&&!has('out/web-build.json')&&!has('mobile'));
  }else if(mode==='open-error'){
    assert.notEqual(code,0);
    assert.match(stderr,/opening failed/);
    assert.ok(!has('mobile'));
  }else if(api){
    assert.equal(code,0,stderr);
    assert.deepEqual(JSON.parse(read('types')),{apis:saved.apis,web:saved.web});
  }else{
    assert.ok(has('out/web-build.json')&&has('mobile'),stderr);
    assert.equal(code,1);
    assert.equal(actions.filter(row=>row[0]==='screenshot').length,entry==='integrated'?4:2);
  }
}
for(const entry of ['incoming','platform','integrated','apis']){
  for(const [mode,signal] of [['open','SIGTERM'],['eval','SIGINT']]){
    test(entry+' '+mode+' 중단 뒤 전용 세션 종료',t=>exercise(t,entry,mode,signal));
  }
  if(live||entry==='apis')test(entry+' 정상 관찰 뒤 전용 세션 종료',t=>exercise(t,entry,'normal'));
  if(!live)test(entry+' 열기 오류 뒤 전용 세션 종료',t=>exercise(t,entry,'open-error'));
}
