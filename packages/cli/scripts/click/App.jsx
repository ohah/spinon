import {useEffect,useRef,useState} from 'react';

export default function App(){
  const [message,setMessage]=useState('설치 중');
  const state=useRef();
  useEffect(()=>{
    const button=document.getElementById('run');
    const guard=new AbortController();
    const signal=guard.signal;
    const s=state.current={step:0,trace:'',count:0,guard};
    const check=(e,phase,current)=>e.target===button&&e.currentTarget===current&&e.eventPhase===phase&&
      e.bubbles&&e.cancelable&&e.composed&&e.type==='click'&&e.isTrusted;
    s.finish=()=>setTimeout(()=>{
      const trace=s.trace;
      s.trace='';
      s.step++;
      if(s.step===3) guard.abort();
      setMessage('기록 '+s.step+' '+trace+' '+s.count);
    },30);
    document.addEventListener('click',e=>{
      if(!e.isTrusted){
        s.manual=e.target===button&&e.eventPhase===1;
        e.stopImmediatePropagation();
        return;
      }
      s.trace+=check(e,1,document)?'C':'?';
      if(s.step===1) e.stopPropagation();
      s.finish();
    },{capture:true,signal});
    button.addEventListener('click',e=>{s.trace+=check(e,2,button)?'T':'?';},{capture:true,signal});
    button.addEventListener('click',e=>{
      s.trace+=check(e,2,button)?'B':'?';
      if(s.step===2) e.preventDefault();
    },{signal});
    document.addEventListener('click',e=>{
      s.trace+=check(e,3,document)?(e.defaultPrevented?'P':'D'):'?';
    },{signal});
    button.dispatchEvent(new Event('click',{bubbles:true,cancelable:true,composed:true}));
    setMessage(s.manual&&s.count===0&&s.trace===''?'합성 0':'합성 오류');
    return ()=>guard.abort();
  },[]);
  function run(){
    const s=state.current;
    s.trace+='R';
    s.count++;
    if(s.guard.signal.aborted||s.trace==='R') s.finish();
  }
  return <div className="page">
    <p>버튼 확인</p><p>{message}</p>
    <button id="run" onClick={run}>실행</button>
    <button disabled onClick={()=>setMessage('비활성 오류')}>정지</button>
  </div>;
}
