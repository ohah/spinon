// 등록 순서와 프레임워크의 위임 위치가 달라도 같은 실제 입력이 도착하는지 본다.
export function trace(show,commit){
  const field=document.querySelector('input');
  const guard=new AbortController(),signal=guard.signal;
  let step=0,calls=0,active,events='',seen='-',request='-',timer;
  let synthetic='Missing',testing=true,extra=0;
  const position=node=>node.selectionStart+'-'+node.selectionEnd;
  function report(){
    show(['Log',step,events||'-',calls,seen,request].join(' '));
  }
  function schedule(){
    if(timer!==undefined)return;
    timer=setTimeout(()=>{
      if(active){
        events+=active.currentTarget===null&&active.eventPhase===0&&
          active.composedPath().length===0&&active.isTrusted&&active.target===field?'F':'?';
      }
      step++;
      report();
      events='';seen=request='-';active=timer=undefined;
    },80);
  }
  document.addEventListener('input',e=>{
    if(testing)return;
    active=e;
    events+=e.target===field&&e.currentTarget===document&&e.eventPhase===1&&
      e.composedPath()[0]===field&&e.isTrusted?'C':'?';
    schedule();
  },{signal,capture:true});
  field.addEventListener('input',e=>{
    if(testing)return;
    events+=e===active&&e.currentTarget===field&&e.eventPhase===2?'T':'?';
    if(step===5)e.stopImmediatePropagation();
  },{signal,capture:true});
  document.addEventListener('input',e=>{
    if(testing)return;
    events+=e===active&&e.eventPhase===3&&!e.defaultPrevented?'B':'?';
  },{signal});
  function change(e){
    if(testing){extra++;return;}
    const raw=e.nativeEvent??e;
    const node=e.target;
    calls++;
    schedule();
    const ok=raw===active&&e.currentTarget===field&&node===field&&raw instanceof InputEvent&&
      raw instanceof UIEvent&&raw.isTrusted&&raw.type==='input'&&raw.bubbles&&raw.composed&&
      !raw.cancelable&&!raw.isComposing&&raw.getTargetRanges().length===0;
    events+=ok?'A':'M';
    const value=node.value;
    seen=value+'_'+(ok?position(node):'x');
    if(ok){
      raw.preventDefault();
      if(raw.defaultPrevented)events+='?';
      if(step===0){
        node.setSelectionRange(1,1);
        node.setSelectionRange(0,1,'backward');
        if(node.selectionDirection!=='backward')events+='?';
      }
      if(step===1)node.selectionEnd=0;
      if(step===2)node.setSelectionRange(0,1);
      if(step===3){node.selectionStart=1;node.selectionEnd=3;}
      if(step===4)e.stopPropagation();
      request=position(node);
    }
    commit(step===2?'A💙B':value);
  }
  const start=setTimeout(()=>{
    // 합성 전송으로 앱이 값을 반영하면 다음 실제 키 입력까지 달라진다.
    if(typeof InputEvent==='function'){
      let counted=0;
      const init={data:'한',inputType:'insertCompositionText',isComposing:true,bubbles:true,cancelable:true};
      const event=new InputEvent('input',init);
      init.data='변경';
      field.addEventListener('input',e=>{
        if(e===event&&!e.isTrusted&&e instanceof UIEvent&&e.target===field&&e.data==='한'&&
          e.isComposing&&e.inputType==='insertCompositionText'&&e.dataTransfer===null&&
          e.getTargetRanges()!==e.getTargetRanges()&&e.getTargetRanges().length===0)counted++;
        e.preventDefault();
      },{once:true,signal});
      const result=field.dispatchEvent(event);
      synthetic=!result&&counted===1&&event.currentTarget===null&&field.value===''?'Checked':'Wrong';
    }
    testing=false;
    show('Log 0 '+synthetic+' '+extra);
  },0);
  return {change,close(){guard.abort();clearTimeout(start);clearTimeout(timer);}};
}
