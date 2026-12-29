// 입력값은 프레임워크가 확정한다. 커서 표시는 선택 이벤트를 받을 때만 갱신한다.
export function trace(show,commit){
  const field=document.querySelector('input');
  const other=document.createElement('input');
  other.setAttribute('value','abcd');
  const guard=new AbortController(),signal=guard.signal;
  let current,timer,actions='',observed='',script='',detached='',live='',position='-',ready=false;
  let sending=false,removed=0,stage=0;
  const at=el=>el.selectionStart+'-'+el.selectionEnd;
  const check=e=>e instanceof Event&&e.bubbles&&e.isTrusted&&!e.cancelable&&!e.composed&&
    !sending&&e.composedPath()[0]===e.target;
  function report(){
    show({script,detached,live:live||'-',position});
  }
  function received(e){
    if(e.target!==field)return;
    const type=e.type==='select'?'S':'C';
    if(!check(e)||current!==e||e.currentTarget!==field||e.eventPhase!==2)observed+='!';
    observed+=type;
    if(ready){
      live+=type;
      position=at(field);
      // Chrome은 대상 리스너와 버블 사이에도 마이크로태스크를 실행한다.
      setTimeout(()=>{
        if(current||removed||observed.includes('!')||e.currentTarget||e.eventPhase||e.composedPath().length)live+='!';
        report();
      },0);
    }
  }
  for(const type of ['select','selectionchange']){
    document.addEventListener(type,e=>{
      if(e.target===field){
        if(!check(e)||e.currentTarget!==document||e.eventPhase!==1||current)observed+='!';
        current=e;
      }
    },{capture:true,signal});
    field.addEventListener(type,received,{signal});
    document.addEventListener(type,e=>{
      if(e.target!==field)return;
      if(!check(e)||e.currentTarget!==document||e.eventPhase!==3||current!==e)observed+='!';
      current=null;
    },{signal});
    other.addEventListener(type,e=>{
      const valid=check(e)&&e.target===other&&e.currentTarget===other&&e.eventPhase===2;
      actions+=valid?(e.type==='select'?'S':'C'):'!';
    },{signal});
    const old=()=>removed++;
    field.addEventListener(type,old);
    field.removeEventListener(type,old);
  }
  const range=(a,b)=>field.setSelectionRange(a,b);
  const operations=[
    ()=>{range(1,3);other.setSelectionRange(0,2);},
    ()=>{range(1,3);other.setSelectionRange(0,2);},
    ()=>{range(3,3);range(1,5);other.selectionDirection='backward';},
    ()=>{field.selectionStart=0;},
    ()=>{field.selectionEnd=3;},
    ()=>{if(field.select)field.select();else observed+='?';},
    ()=>range(5,5),
  ];
  const ranges=['1-3','1-3','1-5','0-5','0-3','0-5','5-5'];
  function next(){
    if(signal.aborted)return;
    if(stage){
      const bad=removed||current||at(field)!==ranges[stage-1];
      script+=(stage>1?'.':'')+(observed||'-')+(bad?'!':'');
      if(stage<=3)detached+=(stage>1?'.':'')+(actions||'-');
      else if(actions)detached+='!';
    }
    actions=observed='';
    if(stage===operations.length){
      ready=true;
      report();
      return;
    }
    sending=true;
    operations[stage++]();
    sending=false;
    timer=setTimeout(next,210);
  }
  timer=setTimeout(next,420);
  return {
    change(e){
      live+='I';
      commit(e.target.value);
      report();
    },
    close(){guard.abort();clearTimeout(timer);},
  };
}
