import {useLayoutEffect,useState} from 'react';

const field=()=>document.getElementById('code');
const positions=el=>[el.selectionStart,el.selectionEnd,el.selectionDirection].join(' ');

function check(){
  const el=document.createElement('input');
  el.setAttribute('value','a💙bc');
  const rows=[];
  const take=()=>rows.push(positions(el));
  take();
  el.setSelectionRange(1,3,'backward');
  take();
  el.setAttribute('value','a💙bc');
  take();
  el.selectionStart=4;
  take();
  el.selectionEnd=1;
  take();
  el.selectionDirection='invalid';
  take();
  el.setSelectionRange(1,5);
  take();
  el.selectionStart=null;
  take();
  el.selectionDirection='forward';
  take();
  const expected=['0 0 none','1 3 backward','1 3 backward','4 4 backward','1 1 backward',
    '1 1 none','1 5 none','0 5 none','0 5 forward'];
  if(rows.join('|')!==expected.join('|'))return 'Position error';
  if(positions(el.cloneNode())!=='0 0 none')return 'Copy error';
  el.setAttribute('type','checkbox');
  for(const key of ['selectionStart','selectionEnd','selectionDirection']){
    if(el[key]!==null)return 'Type error';
    const descriptor=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,key);
    try{descriptor.get.call(document.getElementById('title'));return 'Receiver error';}
    catch(e){if(e.name!=='TypeError')return 'Wrong error';}
    try{el[key]=1;return 'Write error';}
    catch(e){if(e.name!=='InvalidStateError')return 'State error';}
  }
  return 'Checked';
}

export default function Editor(){
  const [{value,count},setState]=useState({value:'',count:0});
  const [live,setLive]=useState('-');
  const [tick,setTick]=useState(0);
  const [checks,setChecks]=useState('Waiting');
  useLayoutEffect(()=>{
    const el=field();
    switch(count){
      case 0:setChecks(check());break;
      case 1:el.selectionEnd=3;el.selectionStart=1;break;
      case 2:el.selectionEnd=1;break;
      case 3:el.setSelectionRange(2,99);break;
      case 5:el.setSelectionRange(0,3);el.setSelectionRange(1,2);break;
      case 6:el.setSelectionRange(0,1);el.selectionDirection='backward';break;
    }
    let timer;
    function sample(){
      const pos=positions(field());
      setLive(last=>last===pos?last:pos);
      timer=setTimeout(sample,110);
    }
    sample();
    return ()=>clearTimeout(timer);
  },[count]);
  return <div className="page">
    <p id="title">Selection</p>
    <input type="text" id="code" aria-label="Code" value={value}
      onChange={event=>{
        const raw=event.target.value;
        setState(prev=>({value:prev.count?raw:'a💙bc',count:prev.count+1}));
      }}/>
    <p>State {count} {value||'-'} {tick}</p>
    <p>{checks}</p>
    <p>Live {live}</p>
    <button onClick={()=>setTick(n=>n+1)}>Tick</button>
    <button onClick={()=>field().setSelectionRange(0,1,'backward')}>Repeat</button>
  </div>;
}
