import {useLayoutEffect,useState} from 'react';

function field(){
  return document.getElementById('code');
}

function verify(){
  const input=field();
  const checks=[];
  const expect=(name,action)=>{
    try{action();}catch(error){checks.push(error.name===name);}
  };
  checks.push(input instanceof HTMLInputElement,input instanceof Element,field()===input);
  expect('TypeError',()=>input.setSelectionRange(1));
  expect('TypeError',()=>input.setSelectionRange(1n,3));
  expect('TypeError',()=>input.setSelectionRange(1,2,Symbol()));
  expect('TypeError',()=>input.setSelectionRange.call(document.getElementById('title'),0,1));
  const copy=input.cloneNode();
  checks.push(copy instanceof HTMLInputElement,copy!==input);
  copy.setAttribute('type','number');
  expect('InvalidStateError',()=>copy.setSelectionRange(0,1));
  const detached=document.createElement('input');
  const calls=[];
  const arg=n=>({valueOf(){calls.push(n);return n;}});
  const direction={toString(){calls.push(3);return 'forward';}};
  checks.push(detached.setSelectionRange(arg(1),arg(2),direction)===undefined,calls.join('')==='123');
  return checks.length===12&&checks.every(Boolean);
}

export default function Editor(){
  const [{value,count},setState]=useState({value:'',count:0});
  const [tick,setTick]=useState(0);
  const [checks,setChecks]=useState('Waiting');
  useLayoutEffect(()=>{
    const input=field();
    switch(count){
      case 0:setChecks(verify()?'Checked':'Error');break;
      case 1:input.setSelectionRange(1,3);break;
      case 2:input.setSelectionRange(3,1);break;
      case 3:input.setSelectionRange(2,99);break;
      case 5:
        input.setSelectionRange(0,3);
        input.setSelectionRange(1,2);
        break;
      case 6:input.setSelectionRange(0,1,'backward');break;
    }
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
    <button onClick={()=>setTick(n=>n+1)}>Tick</button>
    <button onClick={()=>field().setSelectionRange(0,1,'backward')}>Repeat</button>
  </div>;
}
