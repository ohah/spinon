import {useEffect,useState} from 'react';
import {platformButton,subscribePlatformAction} from '@spinon/platform';

export default function App() {
  const [state,setState]=useState({n:0,message:'대기'});
  useEffect(()=>subscribePlatformAction(({action,status})=>{
    setState(({n})=>({n:n+1,message:(n+1)+' '+action+' '+status}));
  }),[]);
  const camera=platformButton('camera');
  return <div className="page">
    <p>기기 요청</p><p className="path">{state.message}</p>
    <button onClick={()=>camera.onClick()}>함수 호출</button>
    <button {...platformButton('selection')}>선택 진동</button>
    <button {...camera}>카메라 권한</button>
  </div>;
}
