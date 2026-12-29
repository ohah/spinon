import {useState} from 'react';

// 앱 입장에서 편집 도중 받은 값과 조합 플래그를 남긴다. 편집기는 별도 사본에서 구동한다.
export default function Editor(){
  const [state,show]=useState({value:'',count:0,flags:'',input:'-'});
  const [tick,refresh]=useState(0);
  function change(event){
    const field=event.target;
    const value=field.value;
    const position=field.selectionStart+'-'+field.selectionEnd;
    const valid=event instanceof InputEvent&&event.isTrusted&&event.type==='input'&&
      event.currentTarget===field&&field===document.querySelector('input');
    const flag=valid?Number(event.isComposing):'?';
    if(state.count===0)field.setSelectionRange(0,1);
    if(event.isComposing)field.setSelectionRange(1,2);
    show(last=>({value,count:last.count+1,flags:last.flags+flag,input:position}));
  }
  return <div className="page">
    <p>Selection</p>
    <input type="text" aria-label="Code" value={state.value} onChange={change}/>
    <p>State {state.count} {state.value||'-'} {tick}</p>
    <p>Input {state.input} {state.flags||'-'}</p>
    <button onClick={()=>refresh(n=>n+1)}>Tick</button>
    <button onClick={()=>document.querySelector('input').setSelectionRange(0,1,'backward')}>Repeat</button>
  </div>;
}
