import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as wait} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';

const live=process.argv.includes('--chrome');
const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
const sessions=()=>JSON.parse(execFileSync(bin,['session','list','--json'],{timeout:30000})).data.sessions;
const modes=['development','production'];

function history(framework){
  const file=new URL('../../../spec/internal/evidence/x05-svelte-2026-12-28/'+framework+'.txt',import.meta.url);
  const rows=readFileSync(file,'utf8').trim().split('\n');
  return modes.map((mode,i)=>{
    const start=5*i;
    assert.ok(rows[start].startsWith(mode+' '));
    return {trace:JSON.parse(rows[start+2]),calls:JSON.parse(rows[start+1].slice('detachedCalls '.length))};
  });
}

// 실제 Chrome을 사용할 때도 adb와 xcrun은 대역만 실행한다.
function recorder(framework,phase,other){
  return `#!${process.execPath}
const {execFileSync}=require('node:child_process');
const {appendFileSync,existsSync,readFileSync,unlinkSync,writeFileSync}=require('node:fs');
const {basename}=require('node:path');
const live=${live},phase=${JSON.stringify(phase)},other=${JSON.stringify(other)};
const args=process.argv.slice(2);
const log=row=>appendFileSync('log',JSON.stringify(row)+'\\n');
const read=name=>readFileSync(name,'utf8');
if(basename(process.argv[1])!=='agent'){
  const ios=basename(process.argv[1])==='xcrun';
  const file=ios?args.at(-1):args[2]==='push'?args[3]:null;
  if(file?.endsWith('.js')){
    const prefix='globalThis.expected=',source=read(file);
    if(!source.startsWith(prefix))throw Error('비교값 누락');
    log(['trace',basename(file),JSON.parse(source.slice(prefix.length,source.indexOf(';\\n')))]);
  }
  log(['device',ios?'ios':'android',args[3],args[2]]);
  if(ios||args.includes('--${framework}-document'))console.log('document=ok rollback=ok tags=9 mock dispatch=ok removed=ok');
  process.exit(0);
}
const [flag,name,action]=args;
const run=()=>execFileSync(${JSON.stringify(bin)},args,{encoding:'utf8',timeout:30000});
if(flag==='session'){
  if(args.join(' ')!=='session list --json')process.exit(2);
  const sessions=live?JSON.parse(run()).data.sessions:other.slice();
  if(!live&&existsSync('owned'))sessions.push(read('owned'));
  if(!live&&existsSync('closing')){
    sessions.push(read('closing'));
    unlinkSync('closing');
  }
  log(['list',sessions]);
  console.log(JSON.stringify({success:true,data:{sessions}}));
  process.exit(0);
}
if(flag!=='--session'||other.includes(name)||!/^${framework}-[0-9a-f-]{36}$/.test(name))process.exit(3);
if(action==='open'){
  if(new URL(args[3]).hostname!=='127.0.0.1')process.exit(4);
  if(!existsSync('owned'))writeFileSync('owned',name,{flag:'wx'});
  writeFileSync('mode',new URL(args[3]).pathname);
}
if(read('owned')!==name)process.exit(5);
log([action,name]);
let output=live?run():'';
if(action===phase&&!existsSync('ready')){
  writeFileSync('ready',name);
  for(let n=0;n<1500&&!existsSync('release');n++)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
  if(!existsSync('release'))process.exit(6);
}
if(action==='close'){
  if(!live)writeFileSync('closing',name,{flag:'wx'});
  unlinkSync('owned');
}
log(['done',action,name]);
if(phase===action+'-error')throw Error('forced-'+action);
if(!live){
  const record=${JSON.stringify(history(framework))}[read('mode')==='/development/'?0:1];
  if(action==='snapshot')output='button [ref=e1]';
  if(action==='eval')output=JSON.stringify(args[3]==='globalThis.finish()'?record.trace:
    args[3]==='globalThis.detachedCalls'?record.calls:'mock');
}
process.stdout.write(output);`;
}

async function exercise(t,framework,phase,signal){
  const cwd=mkdtempSync(join(tmpdir(),'spinon-renderer-close-'));
  const path=name=>join(cwd,name);
  const has=name=>existsSync(path(name));
  const rows=()=>has('log')?readFileSync(path('log'),'utf8').trim().split('\n').map(x=>JSON.parse(x)):[];
  const opened=()=>rows().filter(r=>r[0]==='open').map(r=>r[1]);
  const other=live?sessions():['default',framework+'-old'];
  const source=recorder(framework,phase,other);
  for(const name of ['agent','adb','xcrun'])writeFileSync(path(name),source,{mode:0o700});
  const module=fileURLToPath(new URL('../../'+framework+'/fixture/verify.mjs',import.meta.url));
  const child=spawn(process.execPath,[module,cwd,cwd,'sim','emulator-5590'],{cwd,
    env:{...process.env,TMPDIR:cwd,AGENT_BROWSER_BIN:path('agent'),PATH:cwd+':'+process.env.PATH}});
  const done=once(child,'close');
  const running=()=>child.signalCode===null&&child.exitCode===null;
  child.stdout.resume();
  let stderr='';
  child.stderr.on('data',data=>stderr+=data);
  t.after(async()=>{
    if(!has('release'))writeFileSync(path('release'),'');
    if(running())child.kill('SIGTERM');
    await done;
    if(live)for(const id of new Set(opened())){
      if(!other.includes(id)&&sessions().includes(id)){
        execFileSync(bin,['--session',id,'close'],{timeout:30000});
        assert.ok(!sessions().includes(id));
      }
    }
    rmSync(cwd,{recursive:true,force:true});
  });
  if(signal){
    for(let n=0;n<1200&&running()&&!has('ready');n++)await wait(25);
    assert.ok(has('ready'),stderr);
    assert.ok(child.kill(signal));
    await wait(120);
    writeFileSync(path('release'),'');
  }
  const [code,reason]=await done;
  const log=rows(),ids=opened();
  const leaked=live?ids.filter(id=>sessions().includes(id)).length:Number(has('owned'));
  const actions=log.map(([action])=>action);
  console.log(JSON.stringify({framework,phase,signal,code,reason,actions,remaining:leaked}));
  assert.equal(leaked,0);
  assert.equal(ids.length,phase==='normal'?2:1,stderr);
  assert.equal(new Set(ids).size,ids.length);
  assert.deepEqual(log.filter(r=>r[0]==='close').map(r=>r[1]),ids);
  for(const id of ids){
    assert.ok(!other.includes(id));
    const start=log.findIndex(r=>r[0]==='open'&&r[1]===id);
    assert.equal(log[start-1][0],'list');
    assert.ok(!log[start-1][1].includes(id));
    const end=log.findIndex(r=>r[0]==='close'&&r[1]===id);
    assert.deepEqual(log[end+1],['done','close',id]);
    // 닫기 응답 직후에는 목록에 잠시 남을 수 있다. 다음 열기의 사전 조회와 구분한다.
    let confirmed=end+2;
    while(log[confirmed]?.[0]==='list'&&log[confirmed][1].includes(id))confirmed++;
    assert.equal(log[confirmed]?.[0],'list');
    assert.ok(!log[confirmed][1].includes(id));
    if(!live)assert.equal(confirmed,end+3);
    if(ids.indexOf(id)+1<ids.length)assert.equal(log[confirmed+1][0],'list');
    if(signal)assert.deepEqual(log[end+(phase==='close'?1:-1)],['done',phase,id]);
  }
  if(phase==='normal'){
    assert.deepEqual([code,reason],[0,null],stderr);
    assert.ok(actions.indexOf('device')>actions.lastIndexOf('list'));
    const expected=history(framework).flatMap(({trace},i)=>Array(2).fill(['trace',modes[i]+'.js',trace]));
    assert.deepEqual(log.filter(r=>r[0]==='trace'),expected);
  }else{
    assert.ok(!actions.includes('device'));
    if(signal)assert.deepEqual([code,reason],[null,signal],stderr);
    else {
      assert.deepEqual([code,reason],[1,null],stderr);
      assert.match(stderr,new RegExp('forced-'+phase.split('-')[0]));
    }
  }
}

for(const framework of ['vue','svelte']){
  for(const [phase,signal] of [['normal'],['open','SIGTERM'],['eval','SIGINT'],['close','SIGHUP'],
    ...(live?[]:[['open-error'],['close-error']]) ]){
    test(framework+' '+phase,t=>exercise(t,framework,phase,signal));
  }
}
