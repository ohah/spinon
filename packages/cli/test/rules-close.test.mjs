// --chrome은 웹에서만 실제 도구를 연결한다. 모바일 빌드 바로 앞에서 멈춘다.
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
const chrome=process.env.AGENT_BROWSER_BIN||'agent-browser';
const invoke=(...args)=>execFileSync(chrome,args,{encoding:'utf8',timeout:30000});
const sessions=()=>JSON.parse(invoke('session','list','--json')).data.sessions;
const source=name=>new URL('../'+name,import.meta.url);

function agent(mode,other){
  return `#!${process.execPath}
const fs=require('node:fs');
const args=process.argv.slice(2);
const [option,id,action]=args;
const other=${JSON.stringify(other)},mode=${JSON.stringify(mode)},live=${live};
const run=()=>require('node:child_process').execFileSync(${JSON.stringify(chrome)},args,{encoding:'utf8',timeout:30000});
const log=(...row)=>fs.appendFileSync('log',JSON.stringify(row)+'\\n');
if(option==='session'){
  if(args.join(' ')!=='session list --json')process.exit(2);
  const sessions=live?JSON.parse(run()).data.sessions:other.slice();
  if(!live&&fs.existsSync('owned'))sessions.push(fs.readFileSync('owned','utf8'));
  log('list',sessions);
  console.log(JSON.stringify({success:true,data:{sessions}}));
  process.exit(0);
}
if(option!=='--session'||other.includes(id)||!/^spinon-rules-[a-f0-9-]{36}$/.test(id))process.exit(3);
if(action==='open'){
  if(fs.existsSync('owned')||new URL(args[3]).hostname!=='127.0.0.1')process.exit(4);
  fs.writeFileSync('owned',id);
}else if(fs.readFileSync('owned','utf8')!==id)process.exit(5);
log(action,id);
const response=live?run():'';
if(action===mode&&!fs.existsSync('ready')){
  fs.writeFileSync('ready','');
  for(let i=0;i<1000&&!fs.existsSync('go');i++)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
  if(!fs.existsSync('go'))process.exit(6);
}
if(action==='close')fs.unlinkSync('owned');
log('done',action);
if(mode==='open-error'&&action==='open'||mode==='double'&&(action==='wait'||action==='close'))throw Error(action+' failed');
process.stdout.write(response);`;
}

async function exercise(t,mode,signal,bundler='vite',option='styles'){
  const cwd=mkdtempSync(join(tmpdir(),'spinon-rules-check-'));
  const file=name=>join(cwd,name);
  const has=name=>existsSync(file(name));
  const read=name=>readFileSync(file(name),'utf8');
  const log=()=>has('log')?read('log').trim().split('\n').map(line=>JSON.parse(line)):[];
  const other=live?sessions():['default','spinon-rules-other'];
  mkdirSync(file('src'));
  mkdirSync(file('scripts'));
  symlinkSync(fileURLToPath(source('node_modules')),file('node_modules'),'dir');
  for(const name of ['record-host.mjs','structural-rules.mjs','browser-session.mjs']){
    symlinkSync(fileURLToPath(source('scripts/'+name)),file('scripts/'+name));
  }
  copyFileSync(source('scripts/check-rules.mjs'),file('scripts/check-rules.mjs'));
  writeFileSync(file('agent-browser'),agent(mode,other),{mode:0o700});
  writeFileSync(file('src/main.mjs'),`
    import {writeFileSync,existsSync} from 'node:fs';
    import {setTimeout as wait} from 'node:timers/promises';
    if(process.argv[process.argv.indexOf('--platform')+1]!=='web'){
      writeFileSync('mobile','');process.exit(70);
    }
    if(process.argv[2]==='dev')writeFileSync('server',String(process.pid));
    if(${live})await import(${JSON.stringify(source('src/main.mjs').href)});
    else{
      process.on('SIGINT',()=>{writeFileSync('stopped','');process.exit(0);});
      if(${mode==='server'})writeFileSync('ready','');
      else console.log(JSON.stringify({data:{type:'ready',url:'http://127.0.0.1:9000/'}}));
      for(let i=0;i<600&&!existsSync('end');i++)await wait(20);
    }`);
  writeFileSync(file('src/mcp.mjs'),`
    import {writeFileSync} from 'node:fs';
    writeFileSync('mcp',String(process.pid));
    await import(${JSON.stringify(source('src/mcp.mjs').href)});`);
  const child=spawn(process.execPath,['scripts/check-rules.mjs','out','emulator-5586',
    '11111111-1111-1111-1111-111111111111','unused',bundler,...(option==='default'?[]:['--'+option])],{cwd,
    env:{...process.env,AGENT_BROWSER_BIN:file('agent-browser'),SPINON_SIM_DEVICE_SET:cwd}});
  const done=once(child,'exit');
  let stderr='';
  child.stderr.on('data',chunk=>stderr+=chunk);
  const alive=()=>child.exitCode===null&&child.signalCode===null;
  t.after(async()=>{
    writeFileSync(file('go'),'');
    writeFileSync(file('end'),'');
    if(alive())child.kill('SIGTERM');
    await done;
    if(live)for(const [action,name] of log())if(action==='open'&&!other.includes(name)&&sessions().includes(name)){
      invoke('--session',name,'close');
      for(let i=0;i<100&&sessions().includes(name);i++)await wait(50);
      assert.ok(!sessions().includes(name));
    }
    rmSync(cwd,{recursive:true,force:true});
  });
  if(signal){
    for(let n=0;n<1000&&!has('ready')&&alive();n++)await wait(25);
    assert.ok(has('ready'),stderr);
    assert.ok(child.kill(signal));
    await wait(100);
    writeFileSync(file('go'),'');
  }
  const [code,reason]=await done;
  const rows=log();
  const actions=rows.filter(([action])=>action!=='list'&&action!=='done');
  const names=actions.filter(([action])=>action==='open').map(row=>row[1]);
  const remaining=live?names.filter(id=>sessions().includes(id)).length:Number(has('owned'));
  const servers=['server','mcp'].filter(has);
  console.log(JSON.stringify({mode,bundler,option,code,reason,actions:actions.map(r=>r[0]),remaining,servers,mobile:has('mobile')}));
  assert.equal(remaining,0,stderr);
  assert.deepEqual([code,reason],signal?[null,signal]:[1,null],stderr);
  assert.equal(has('mobile'),mode==='normal',stderr);
  assert.ok(has('server'),stderr);
  if(!live)assert.ok(has('stopped'));
  for(const role of servers){
    assert.throws(()=>process.kill(Number(read(role)),0),{code:'ESRCH'});
  }
  if(mode==='server'){assert.deepEqual(actions,[]);return;}
  assert.equal(names.length,1);
  assert.ok(actions.every(([,name])=>name===names[0]));
  assert.equal(actions.filter(([a])=>a==='close').length,1);
  assert.equal(actions.at(-1)[0],'close');
  assert.equal(rows.at(-1)[0],'list');
  assert.ok(!rows.at(-1)[1].includes(names[0]));
  if(signal&&mode!=='close'){
    const i=rows.findIndex(([a,b])=>a==='done'&&b===mode);
    assert.ok(i>0&&rows[i+1][0]==='close');
  }
  if(mode==='double'){
    assert.match(stderr,/wait failed/);
    assert.match(stderr,/close failed/);
  }
  if(mode==='open-error')assert.match(stderr,/open failed/);
  if(mode==='normal'||mode==='eval')assert.ok(has('mcp'));
  if(mode==='normal'){
    for(const generation of [1,2]){
      const result=JSON.parse(read('out/web-'+generation+'.json'));
      assert.equal(result.generation,generation);
      assert.equal(result.stale,generation===2);
      assert.deepEqual(result.node,result.mcp);
      if(option==='styles'){
        assert.equal(Object.keys(result.oracle).length,53);
        assert.deepEqual(result.node.resolvedStyle,result.oracle);
      }else{
        assert.ok(result.oracle.color&&result.oracle.fontSize);
      }
      assert.ok(has('out/web-'+generation+'.png'));
    }
  }
}
test('rules 열기 중단',t=>exercise(t,'open','SIGTERM'));
if(live){
  test('rules MCP 조회 뒤 평가 중단',t=>exercise(t,'eval','SIGINT'));
  test('rules 닫기 중단',t=>exercise(t,'close','SIGHUP'));
  for(const bundler of ['vite','rspack'])for(const option of ['styles','default','structural','media','inherited']){
    test('rules 규칙 조회 '+bundler+' '+option,t=>exercise(t,'normal',undefined,bundler,option));
  }
}else{
  test('rules 서버 준비 중단',t=>exercise(t,'server','SIGINT'));
  test('rules 관찰 중단',t=>exercise(t,'wait','SIGHUP'));
  for(const mode of ['open-error','double'])test('rules 오류 '+mode,t=>exercise(t,mode));
}
