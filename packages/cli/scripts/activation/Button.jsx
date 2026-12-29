import {useEffect,useRef,useState} from 'react';

export default function App(){
  const [next,setNext]=useState(false);
  const [buttons,button]=useState(0);
  const [links,link]=useState(0);
  const observed=useRef(0);
  const captured=useRef(null);
  useEffect(()=>{
    const record=e=>{
      captured.current=e;
      observed.current+=e.isTrusted&&e.eventPhase===1?1:100;
    };
    document.addEventListener('click',record,true);
    const timer=setTimeout(()=>setNext(true),1600);
    return ()=>{
      document.removeEventListener('click',record,true);
      clearTimeout(timer);
    };
  },[]);
  function accept(event,tag,update){
    if(!event||event!==captured.current||event.target.localName!==tag||
      event.currentTarget!==event.target||event.eventPhase!==2)observed.current+=100;
    captured.current=null;
    update(n=>n+1);
  }
  return <div>
    <button key={next?'b':'a'} onClick={e=>accept(e,'button',button)}>{next?'새 버튼':'이전 버튼'}</button>
    <a key={next?'d':'c'} href="#entry" onClick={e=>accept(e,'a',link)}>{next?'새 링크':'이전 링크'}</a>
    <button disabled>비활성</button>
    <p>{'누계 '+buttons+' '+links+' '+observed.current}</p>
  </div>;
}
