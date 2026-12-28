import {useState,useSyncExternalStore} from 'react';
import {getPlatformState,subscribePlatformState} from '@spinon/platform';

const marker=crypto.randomUUID().slice(0,8);
let active=getPlatformState().active;
let pauses=0;
subscribePlatformState(state=>{
  if(active&&!state.active) pauses++;
  active=state.active;
});
let clicks=0, timers=0, frames=0;

export default function App(){
  const state=useSyncExternalStore(subscribePlatformState,getPlatformState);
  const s=state.safeArea;
  const [count,setCount]=useState('0 0 0');
  function advance() {
    clicks++;
    setTimeout(()=>{
      timers++;
      requestAnimationFrame(()=>{
        frames++;
        setCount([clicks,timers,frames].join(' '));
      });
    },10);
  }
  return <div className="page">
    <p>회전 시험</p>
    <p>{'세션 '+marker}</p>
    <p>{(state.active?'활성 ':'정지 ')+pauses}</p>
    <p>{s?'여백 '+[s.top,s.right,s.bottom,s.left].join(' '):'여백 미상'}</p>
    <p>{'입력 '+count}</p>
    <button onClick={advance}>증가</button>
  </div>;
}
