// 빈 문서 수집은 배율마다 독립된 세션을 사용한다. open 응답이 늦어지면 반환을 기다린 뒤 닫는다.
import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {setTimeout as wait} from 'node:timers/promises';
import {promisify} from 'node:util';
import {watchInterrupt} from './dev-interrupt.mjs';

const execute=promisify(execFile);

export async function blankBrowser(prefix,scale,observe){
  const name=prefix+'-'+randomUUID();
  const {PATH,HOME,USER,TMPDIR}=process.env;
  const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
  const run=async(...args)=>(await execute(bin,args,{env:{PATH,HOME,USER,TMPDIR},timeout:30000})).stdout;
  const command=(...args)=>run('--session',name,...args);
  async function listed(){
    let reply;
    try {reply=JSON.parse(await run('session','list','--json'));}
    catch(cause){throw new Error('브라우저 세션 목록을 읽지 못했습니다',{cause});}
    const sessions=reply?.data?.sessions;
    assert.ok(reply?.success===true&&Array.isArray(sessions)&&sessions.every(s=>typeof s==='string'),
      '브라우저 세션 목록을 읽지 못했습니다');
    return sessions.includes(name);
  }
  async function close(){
    let failure;
    for(let attempt=0;attempt<2;attempt++){
      try {await command('close');}
      catch(error){failure??=error;}
      const deadline=performance.now()+3000;
      do {
        let present;
        try {present=await listed();}
        catch(error){
          if(failure)throw new AggregateError([failure,error],'종료와 목록 조회 실패');
          throw error;
        }
        if(!present){
          if(failure)throw failure;
          return;
        }
        await wait(100);
      }while(performance.now()<deadline);
    }
    throw failure??new Error('전용 브라우저 세션이 남아 있습니다. '+name);
  }
  const {signal,finish}=watchInterrupt(true);
  const errors=[];
  let opening=false,result;
  try {
    assert.ok(!(await listed()),'사용 중인 브라우저 세션입니다');
    signal.throwIfAborted();
    opening=true;
    const flags=scale===undefined?[]:['--args','--force-device-scale-factor='+scale];
    await command(...flags,'open','about:blank');
    signal.throwIfAborted();
    result=await observe(async source=>{
      signal.throwIfAborted();
      const stdout=await command('eval',source);
      signal.throwIfAborted();
      return JSON.parse(stdout);
    });
  }catch(error){errors.push(error);}
  finally{await finish(errors,opening?[close]:[]);}
  signal.throwIfAborted();
  return result;
}
