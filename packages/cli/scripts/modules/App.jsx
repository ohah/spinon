import {useState} from 'react';
import {getPlatformState,platformButton,subscribePlatformAction} from '@spinon/platform';
import {getModule,apiVersion,modules,registrationId} from './generated/modules.mjs';
import {call,moduleId} from './generated/native.mjs';

function check(success,step){
  if(!success)throw Error(step);
}
async function run(n){
  const kind=name=>getModule(name,apiVersion);
  check(/^[a-f0-9]{64}$/.test(registrationId),'등록 지문');
  check(Object.isFrozen(modules)&&Object.keys(modules).length===5,'등록');
  check(kind('extension').id===moduleId&&kind('extension').name==='camera'&&
    kind('camera').permission==='camera'&&kind('extension').permission==='none','권한');
  for(const [key,api,expected] of [['storage','0.0.0','VERSION'],['file',apiVersion,'UNAVAILABLE']]){
    let code;
    try { getModule(key,api); } catch(error){code=error.code;}
    check(code===expected,expected);
  }
  const {platform,active}=getPlatformState();
  check(kind('state').invocation==='read-subscribe'&&active,'화면');
  const user='test',key='document',value=String(72+n);
  check(kind('storage').methods.includes('set'),'설정');
  const storage=globalThis.spinonStorage;
  await storage.set(user,key,value);
  check(await storage.get(user,key)===value,'읽기');
  await storage.remove(user,key);
  check(await storage.get(user,key)===null,'삭제');
  const controller=new AbortController();
  controller.abort();
  for(const [name,expected,send] of [
    ['network','AbortError',signal=>fetch('https://example.invalid/test',{signal})],
    ['extension','CANCELLED',signal=>call('format',value,{signal})],
  ]){
    check(kind(name).cancel==='signal',name);
    let code;
    try {await send(controller.signal);} catch(error){code=error.name==='AbortError'?error.name:error.code;}
    check(code===expected,name+' 취소');
  }
  const results=[];
  const off=subscribePlatformAction(event=>results.push(event.status));
  const button=platformButton('camera');
  try {button.onClick();} finally {off();}
  button.onClick();
  check(results.length===1&&results[0]==='unavailable','권한 대체');
  let message;
  try {message=await call('format',value);}
  catch(error){
    check(platform==='web'&&error.code==='UNAVAILABLE','웹 대체');
    message='web '+value;
  }
  check(message===platform+' '+value,'확장');
  return message;
}

export default function App(){
  const [state,setState]=useState('대기');
  const [step,next]=useState(1);
  async function inspect(){
    setState('호출 중');
    try {
      const result=await run(step);
      setState(result);
      next(step+1);
    } catch(error){setState('실패 '+error.message);}
  }
  return <div className="page">
    <p>모듈 비교</p>
    <p>{state}</p>
    <button disabled={state==='호출 중'} onClick={inspect}>확인</button>
  </div>;
}
