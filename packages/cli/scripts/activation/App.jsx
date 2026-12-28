import {useEffect,useState} from 'react';

export default function App(){
  const [next,setNext]=useState(false);
  const [buttons,button]=useState(0);
  const [links,link]=useState(0);
  useEffect(()=>{
    const timer=setTimeout(()=>setNext(true),1600);
    return ()=>clearTimeout(timer);
  },[]);
  return <div>
    <button key={next?'b':'a'} onClick={()=>button(n=>n+1)}>{next?'새 버튼':'이전 버튼'}</button>
    <a key={next?'d':'c'} href="#entry" onClick={()=>link(n=>n+1)}>{next?'새 링크':'이전 링크'}</a>
    <button disabled>비활성</button>
    <p>{'누계 '+buttons+' '+links}</p>
  </div>;
}
