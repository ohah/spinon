import {useState} from 'react';
import {call} from './generated/native.mjs';
import {call as stale} from './previous/native.mjs';

const web=typeof window!=='undefined';
const confirm=value=>{if(!value) throw Error('검사 오류');};
async function reject(result,code) {
  try {await result;}
  catch (error) {confirm(error.code===code);return;}
  throw Error('거절 필요');
}
export default function App() {
  const [message,setMessage]=useState('대기');
  const [busy,setBusy]=useState(false);
  const invoke=fn=>async()=>{
    setBusy(true);
    try {setMessage(await fn());}
    catch (error) {setMessage('실패 '+(error.code||error.message));}
    finally {setBusy(false);}
  };
  async function echo() {
    const text='메모\0🌿73';
    if (web) {
      confirm(typeof globalThis.spinonNative==='undefined');
      await reject(call('format',text),'UNAVAILABLE');
      return '웹 대체 73';
    }
    const value=await call('format',text);
    const platform=value.split(' ')[0];
    confirm(value===platform+' '+text);
    return platform+' 메모 73';
  }
  async function verify() {
    await reject(call('bad',''),'METHOD');
    await reject(call('format','\ud800'),'INPUT');
    await reject(call('format','한'.repeat(21846)),'LIMIT');
    const stopped=new AbortController();
    stopped.abort();
    await reject(call('format','',{signal:stopped.signal}),'CANCELLED');
    if (web) return '웹 거절 4';
    await reject(stale('format',''),'VERSION');
    await reject(call('fail',''),'NATIVE');
    await reject(call('invalid',''),'NATIVE');
    await reject(call('limit',''),'LIMIT');
    const jobs=Array.from({length:16},()=>new AbortController());
    const cancelled=jobs.map(({signal})=>reject(call('wait','',{signal}),'CANCELLED'));
    await reject(call('format',''),'BUSY');
    await new Promise(done=>setTimeout(done,90));
    for (const controller of jobs) controller.abort();
    await Promise.all(cancelled);
    confirm((await call('format','정상')).endsWith(' 정상'));
    return '모바일 거절 25';
  }
  async function pause() {
    setMessage('작업 중');
    return await call('pause','');
  }
  return <div className="page">
    <p>모듈 호출</p><p>{message}</p>
    <button disabled={busy} onClick={invoke(echo)}>표시</button>
    <button disabled={busy} onClick={invoke(verify)}>거절 검사</button>
    {!web && <button disabled={busy} onClick={invoke(pause)}>복귀 검사</button>}
  </div>;
}
