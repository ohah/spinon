// CLI의 기본 카운터 웹 빌드에만 사용한다. 실제 명령의 반환 직전을 제어한다.
import assert from "node:assert/strict";
import {execFileSync,spawn} from "node:child_process";
import {once} from "node:events";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {setTimeout as wait} from "node:timers/promises";
import {fileURLToPath} from "node:url";

const script=fileURLToPath(new URL("./check-counter.mjs",import.meta.url));
const web=resolve(process.argv[2]);
const bin=process.env.AGENT_BROWSER_BIN||"agent-browser";
const run=(...args)=>execFileSync(bin,args,{encoding:"utf8",timeout:20000});
const list=()=>JSON.parse(run("session","list","--json")).data.sessions;
for(const [command,signal] of [["open","SIGTERM"],["snapshot","SIGINT"]]){
  const before=list();
  const cwd=mkdtempSync(join(tmpdir(),"spinon-chrome-"));
  const wrapper=join(cwd,"record.cjs");
  const read=file=>readFileSync(join(cwd,file),"utf8");
  const has=file=>existsSync(join(cwd,file));
  writeFileSync(wrapper,`#!${process.execPath}
const {writeFileSync,existsSync}=require("node:fs");
const args=process.argv.slice(2);
if(args[2]==="open")writeFileSync("opened",JSON.stringify(args),{flag:"wx"});
const {status}=require("node:child_process").spawnSync(${JSON.stringify(bin)},args,{stdio:"inherit",timeout:20000});
if(status===0&&args[2]===${JSON.stringify(command)}){
  writeFileSync("ready","");
  for(let i=0;i<2000&&!existsSync("release");i++)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
}
if(status===0&&args[2]==="close")writeFileSync("closed",args[1],{flag:"wx"});
process.exit(status??1);
`,{mode:0o700});
  const child=spawn(process.execPath,[script,web],{cwd,env:{...process.env,AGENT_BROWSER_BIN:wrapper}});
  let errors="";
  child.stderr.on("data",b=>{errors+=b;});
  const done=once(child,"close");
  const alive=()=>child.exitCode===null&&child.signalCode===null;
  const release=()=>writeFileSync(join(cwd,"release"),"");
  const owned=()=>{
    if(!has("opened"))return;
    const [option,id,action,url]=JSON.parse(read("opened"));
    assert.equal(option,"--session");
    assert.equal(action,"open");
    assert.match(id,/^spinon-record-[a-f0-9-]{36}$/);
    assert.ok(!before.includes(id));
    assert.match(url,/^http:\/\/127\.0\.0\.1:\d+\/$/);
    return {id,url};
  };
  try{
    for(let i=0;i<1500&&!has("ready")&&alive();i++)await wait(20);
    assert.ok(has("ready"),errors);
    const {id,url}=owned();
    assert.ok(list().includes(id));
    const version=JSON.parse(run("--session",id,"eval","({ua:navigator.userAgent})")).ua;
    assert.match(version,/Chrome\//);
    assert.ok(child.kill(signal));
    await wait(100);
    assert.ok(!has("closed"));
    release();
    assert.deepEqual(await done,[null,signal],errors);
    assert.equal(read("closed"),id);
    assert.ok(!list().includes(id));
    await assert.rejects(fetch(url,{signal:AbortSignal.timeout(2000)}),e=>e.cause?.code==="ECONNREFUSED");
    console.log(JSON.stringify({command,signal,version,closed:true,remaining:false,server:false}));
  }finally{
    release();
    if(alive())child.kill("SIGTERM");
    await done;
    const session=owned();
    if(session&&list().includes(session.id)){
      run("--session",session.id,"close");
      for(let i=0;i<30&&list().includes(session.id);i++)await wait(100);
      assert.ok(!list().includes(session.id));
    }
    rmSync(cwd,{recursive:true,force:true});
  }
}
