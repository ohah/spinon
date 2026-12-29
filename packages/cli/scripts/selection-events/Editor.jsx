import {useEffect,useState} from 'react';

export default function Editor(){
  const [value,commit]=useState('a💙bc');
  const [log,show]=useState({events:'',last:'-'});
  useEffect(()=>{
    const input=document.querySelector('input');
    const guard=new AbortController();
    const listen=event=>{
      const type=event.type==='select'?'S':event.type==='input'?'I':'C';
      const kind=event.isTrusted&&event.target===input&&event.currentTarget===input?type:'?';
      const last=input.selectionStart+'-'+input.selectionEnd;
      show(old=>({events:old.events+kind,last}));
    };
    for(const name of ['selectionchange','select','input']){
      input.addEventListener(name,listen,{signal:guard.signal});
    }
    return ()=>guard.abort();
  },[]);
  return <div className="page">
    <p>Selection</p>
    <input type="text" aria-label="Code" value={value} onChange={e=>commit(e.target.value)}/>
    <p>State {value}</p>
    <p>Seen {log.events||'-'} {log.last}</p>
  </div>;
}
