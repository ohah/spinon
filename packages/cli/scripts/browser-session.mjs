// 열기를 보낸 뒤에는 응답이 늦거나 명령에 실패해도 같은 이름으로 정리한다.
import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {once} from 'node:events';
import {randomUUID} from 'node:crypto';
import {setTimeout as wait} from 'node:timers/promises';
import {promisify} from 'node:util';
import {watchInterrupt} from './dev-interrupt.mjs';

const execute=promisify(execFile);

export async function browserSession(prefix,open,observe,cleanup=[],onInterrupt,{timeout=30000,maxBuffer=1024*1024}={}){
  const name=prefix+'-'+randomUUID();
  const {PATH,HOME,USER,TMPDIR}=process.env;
  const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
  const run=async(...args)=>(await execute(bin,args,{env:{PATH,HOME,USER,TMPDIR},timeout,maxBuffer})).stdout;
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
    const args=await open(signal);
    signal.throwIfAborted();
    opening=true;
    await command(...args);
    signal.throwIfAborted();
    result=await observe(async(...args)=>{
      signal.throwIfAborted();
      const stdout=await command(...args);
      signal.throwIfAborted();
      return stdout;
    }, {name,signal,version:()=>run('--version')});
  }catch(error){errors.push(error);}
  finally{await finish(errors,opening?[close,...cleanup]:cleanup,onInterrupt);}
  // 번들러의 신호 처리기가 남아 있으면 재전송한 신호가 이벤트 루프에서
  // 처리되기 전에 예외가 먼저 프로세스를 종료하지 않도록 한다.
  if(signal.aborted&&process.listenerCount(signal.reason)>0){
    await new Promise(resolve=>setImmediate(()=>setImmediate(resolve)));
  }
  signal.throwIfAborted();
  return result;
}

export function localBrowser(prefix,server,path,observe,onInterrupt){
  return browserSession(prefix,async()=>{
    // 네트워크 시험은 빌드에 실제 포트를 기록하므로 서버가 이미 열려 있다.
    if(!server.listening){
      server.listen(0,'127.0.0.1');
      await once(server,'listening');
    }
    return ['open','http://127.0.0.1:'+server.address().port+path];
  },observe,[()=>{
    server.close();
    server.closeAllConnections();
  }],onInterrupt);
}
