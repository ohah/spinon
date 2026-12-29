import {useLayoutEffect, useState} from 'react';

export default function App() {
  const [state,setState]=useState({value:'',count:0});
  const [tick,setTick]=useState(0);
  const {value,count}=state;
  useLayoutEffect(()=>{
    const field=document.getElementById('code');
    if(count===1) {
      field.setSelectionRange(1,3);
      // 선택 뒤 새 문서가 표시되어도 같은 요청을 되풀이하지 않는다.
      const id=setTimeout(()=>setTick(n=>n+1),250);
      return ()=>clearTimeout(id);
    }
    if(count===2)field.setSelectionRange(3,1);
    if(count===3)field.setSelectionRange(2,99);
  },[count]);
  return <div className="page">
    <p>Selection</p>
    <input type="text" id="code" aria-label="Code" value={value}
      onChange={event=>{
        const raw=event.target.value;
        setState(previous=>({value:previous.count?raw:'a💙bc',count:previous.count+1}));
      }}/>
    <p>State {count} {value||'-'} {tick}</p>
  </div>;
}
