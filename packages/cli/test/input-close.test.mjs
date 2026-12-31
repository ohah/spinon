// --chrome을 지정하면 명령 기록기가 실제 전용 세션의 open 응답만 지연한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';

const live=process.argv.includes('--chrome');
const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
const real=(...args)=>execFileSync(bin,args,{encoding:'utf8',timeout:15000});
const sessions=()=>JSON.parse(real('session','list','--json')).data.sessions;
function wrapper(mode){
  return `#!${process.execPath}
const {appendFileSync,existsSync,readFileSync,writeFileSync}=require('node:fs');
const args=process.argv.slice(2);
const [option,name,command]=args;
const mode=${JSON.stringify(mode)};
appendFileSync('actions',JSON.stringify(args.slice(0,3))+'\\n');
if(${live}){
  // 실제 명령은 이번 실행이 열기로 등록한 세션에만 허용한다.
  if(option==='--session'){
    if(command==='open'){
      if(!/^spinon-(required|validity|record)-[a-f0-9-]{36}$/.test(name)||
        JSON.parse(readFileSync('sessions','utf8')).includes(name))process.exit(12);
      writeFileSync('owned',name,{flag:'wx'});
    }else if(!['eval','close'].includes(command)||name!==readFileSync('owned','utf8')||
      (command==='close'&&args.length!==3))process.exit(13);
  }else if(args.join(' ')!=='session list --json')process.exit(14);
  const r=require('node:child_process').spawnSync(${JSON.stringify(bin)},args,{stdio:'inherit',timeout:16000});
  if(r.status!==0)process.exit(r.status??9);
}else{
  const list=JSON.parse(readFileSync('sessions','utf8'));
  const save=names=>writeFileSync('sessions',JSON.stringify(names));
  if(option==='session')console.log(JSON.stringify({success:true,data:{sessions:list}}));
  else if(command==='open')save([...list,name]);
  else if(command==='eval'){
    const navigator={userAgent:'stub'},document={compatMode:'CSS1Compat'};
    if(mode==='utf16'){
      const value=require('node:vm').runInNewContext(args[3],{
        navigator,document,devicePixelRatio:1,innerWidth:1280,innerHeight:640,matchMedia:()=>({matches:false}),
      });
      // 명령 경계에서 짝 없는 서로게이트를 포함한 문자열은 전송 실패로 판정한다.
      if(value.rows?.some(s=>!s.isWellFormed()))process.exit(15);
      console.log(JSON.stringify(value));
    }else{
      const data={userAgent:'stub',version:'stub',compat:'CSS1Compat',rows:{}};
      console.log(JSON.stringify(args[3].includes('JSON.stringify(')?{payload:JSON.stringify(data)}:data));
    }
  }else if(command==='close')save(list.filter(n=>n!==name));
  else process.exit(11);
}
if(command==='open'&&mode==='interrupt'){
  writeFileSync('ready','');
  const until=Date.now()+7000;
  while(!existsSync('resume')&&Date.now()<until)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
}
`;
}

const cases=[['required','normal'],['required','write'],['required','interrupt'],
  ['validity','normal'],['validity','write'],['validity','interrupt'],['unicode','utf16']];
for(const [probe,mode] of cases){
  test('입력 기준 수집기 종료 · '+probe+' · '+mode,async t=>{
    const capture=new URL('../scripts/input-reference.mjs',import.meta.url).href;
    const path=mode==='utf16'?'unicode.mjs':fileURLToPath(new URL('../scripts/'+probe+'/reference.mjs',import.meta.url));
    const before=live?sessions():['default','spinon-record-another'];
    const cwd=mkdtempSync(join(tmpdir(),'spinon-input-close-'));
    const put=(name,text)=>writeFileSync(join(cwd,name),text,{mode:0o700});
    const read=name=>readFileSync(join(cwd,name),'utf8');
    const exists=name=>existsSync(join(cwd,name));
    const actions=()=>read('actions').split('\n').filter(Boolean).map(s=>JSON.parse(s));
    const names=()=>actions().filter(([option,id,op])=>option==='--session'&&op==='open'&&
      /^spinon-(required|validity|record)-[a-f0-9-]{36}$/.test(id)&&!before.includes(id)).map(a=>a[1]);
    put('sessions',JSON.stringify(before));
    put('actions','');
    put('agent.cjs',wrapper(mode));
    if(mode==='utf16')put(path,`
      import {inputReference} from '${capture}';
      await inputReference(process.argv[2],function observe(){
        return {userAgent:navigator.userAgent,compat:document.compatMode,
          rows:[String.fromCharCode(0xd800),String.fromCharCode(0xdc00),String.fromCharCode(92)+'ud800','한글\u{1F33F}']};
      });
    `);
    if(mode==='write')put('result','previous');
    const child=spawn(process.execPath,[path,'result'],{
      cwd,env:{...process.env,AGENT_BROWSER_BIN:join(cwd,'agent.cjs')},stdio:['ignore','ignore','pipe']});
    const done=once(child,'close');
    let error='';
    child.stderr.on('data',part=>{error+=part;});
    const timer=setTimeout(()=>child.kill('SIGKILL'),45000);
    try{
      if(mode==='interrupt'){
        for(let i=0;i<1000&&!exists('ready')&&child.exitCode===null&&child.signalCode===null;i++)await sleep(20);
        assert.ok(exists('ready'),error);
        if(live)assert.ok(sessions().includes(names()[0]));
        assert.ok(child.kill('SIGTERM'));
        await sleep(100);
        put('resume','');
      }
      const [code,signal]=await done;
      const after=live?sessions():JSON.parse(read('sessions'));
      const opened=names();
      const closed=actions().filter(a=>a[2]==='close').map(a=>a[1]);
      const left=opened.filter(n=>after.includes(n));
      const version=(mode==='normal'||mode==='utf16')&&exists('result')?JSON.parse(read('result')).userAgent:null;
      t.diagnostic(JSON.stringify({probe,mode,code,signal,opened:opened.length,closed:closed.length,
        left:left.length,version}));
      assert.equal(opened.length,1,error);
      assert.deepEqual(closed,opened);
      assert.deepEqual(left,[]);
      if(!live)assert.deepEqual(after,before);
      assert.equal(signal,mode==='interrupt'?'SIGTERM':null,error);
      assert.equal(code,mode==='interrupt'?null:mode==='write'?1:0,error);
      if(mode==='interrupt'){
        assert.ok(!exists('result'));
        assert.ok(!actions().some(a=>a[2]==='eval'));
      }else if(mode==='write'){
        assert.match(error,/EEXIST/);
        assert.equal(read('result'),'previous');
      }else if(mode==='utf16'){
        assert.deepEqual(JSON.parse(read('result')).rows,['\ud800','\udc00','\\ud800','한글\u{1F33F}']);
        if(live)assert.match(version,/Chrome\//);
      }else if(live){
        assert.match(version,/Chrome\//);
        const source=new URL('../../../spec/internal/evidence/c20-'+probe+'-2026-12-31/chrome.json',import.meta.url);
        assert.equal(read('result'),readFileSync(source,'utf8'));
      }else assert.equal(version,'stub');
    }finally{
      put('resume','');
      if(child.exitCode===null&&child.signalCode===null){child.kill('SIGTERM');await done;}
      clearTimeout(timer);
      if(live)for(const name of names())if(sessions().includes(name)){
        t.diagnostic('외부 정리 필요');
        real('--session',name,'close');
        for(let i=0;i<30&&sessions().includes(name);i++)await sleep(100);
        assert.ok(!sessions().includes(name));
      }
      rmSync(cwd,{recursive:true,force:true});
    }
  });
}
