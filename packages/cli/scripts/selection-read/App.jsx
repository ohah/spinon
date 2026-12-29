import {useLayoutEffect,useState} from 'react';

function read(){
  const el=document.getElementById('code');
  if(typeof el?.selectionStart!=='number')return 'Missing';
  return [el.selectionStart,el.selectionEnd,el.selectionDirection].join(' ');
}

export default function App(){
  const [form,setForm]=useState({value:'',count:0,input:'-'});
  const [live,setLive]=useState('-');
  const [request,setRequest]=useState('-');
  const {value,count,input}=form;
  useLayoutEffect(()=>{
    const el=document.getElementById('code');
    if(count===1){
      el.setSelectionRange(1,3,'backward');
      setRequest(read());
    }
    if(count===3){
      el.setSelectionRange(1,2);
      setRequest(read());
    }
    let timer;
    function sample(){
      const next=read();
      setLive(last=>last===next?last:next);
      timer=setTimeout(sample,150);
    }
    sample();
    return ()=>clearTimeout(timer);
  },[count]);
  return <div className="page">
    <p>Selection</p>
    <input type="text" id="code" aria-label="Code" value={value}
      onChange={event=>{
        const raw=event.target.value;
        const pos=read();
        setForm(last=>({value:last.count?raw:'a💙bc',count:last.count+1,input:pos}));
      }}/>
    <p>State {count} {value||'-'}</p>
    <p>Input {input}</p>
    <p>Request {request}</p>
    <p>Live {live}</p>
  </div>;
}
