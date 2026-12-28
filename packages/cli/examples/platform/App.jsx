import { useState,useSyncExternalStore } from 'react';
import { getPlatformState,subscribePlatformState } from '@spinon/platform';

const history=[];
let disposed=0;
function track({active}) {
  const value=active?'활성':'정지';
  if (history.at(-1)!==value) history.push(value);
  if (history.length>4) history.shift();
}
let available=true;
try {track(getPlatformState());}
catch {available=false;}
if (available) {
  const release=subscribePlatformState(()=>disposed++);
  release();
  subscribePlatformState(track);
}
function Details() {
  const state=useSyncExternalStore(subscribePlatformState,getPlatformState);
  const {platform,safeArea,keyboardHeight}=state;
  const [text,setText]=useState('');
  return <div className="page">
    <p>화면 상태</p>
    <p>{platform+' '+(state.active?'활성':'정지')}</p>
    <p>{safeArea?'여백 '+[safeArea.top,safeArea.right,safeArea.bottom,safeArea.left].join(' '):'여백 미상'}</p>
    <p>{keyboardHeight===null?'키보드 미상':'키보드 '+keyboardHeight}</p>
    <p>{history.join(' ')}</p>
    <p>{'해제 후 '+disposed}</p>
    <input type="text" aria-label="번호" placeholder="번호" value={text}
      onChange={event=>setText(event.target.value)}/>
    <p>{'입력 '+text}</p>
  </div>;
}
export default function App() {
  return available?<Details/>:<p>화면 상태 미지원</p>;
}
