// 각 전파 단계에서 같은 편집기를 가리키는지 확인하고 다음 작업에서 화면에 반영한다.
export function trace(show){
  const a=document.getElementById('a'),b=document.getElementById('b');
  const guard=new AbortController();
  const key=field=>field===a?'A':field===b?'B':field==null?'-':'?';
  const active=()=>{
    const current=document.activeElement;
    if(current===undefined)return '?';
    return current===(document.body||document.documentElement)?'-':key(current);
  };
  let events='',links='',handlers='',capture='',bubble='',bad=0,edits=0,timer;
  const code={focus:'F',focusin:'I',blur:'B',focusout:'O'};
  function report(){
    clearTimeout(timer);
    timer=setTimeout(()=>{
      if(!guard.signal.aborted)show({
        events:events||'-',links:links||'-',handlers:handlers||'-',
        state:[active(),capture.length,bubble.length,edits,bad].join(' '),
      });
    },40);
  }
  function check(e,target,phase){
    const letter=code[e.type],name=key(e.target),incoming=letter==='F'||letter==='I';
    const token=name==='A'?letter:letter.toLowerCase();
    if(!(e instanceof FocusEvent&&e instanceof UIEvent&&e.isTrusted&&e.composed&&!e.cancelable&&
        e.bubbles===(letter==='I'||letter==='O')&&e.detail===0&&e.view===globalThis&&
        e.currentTarget===target&&e.eventPhase===phase&&active()===(incoming?name:'-')&&
        e.composedPath()[0]===e.target&&e.composedPath().includes(document)))bad++;
    if(phase===1)capture+=token;
    if(phase===3)bubble+=token;
    if(phase===2){
      events+=token;
      links+=key(e.relatedTarget);
      if(e.target!==target||capture!==events)bad++;
    }
    report();
  }
  for(const type of Object.keys(code)){
    for(const [target,phase] of [[document,1],[a,2],[b,2],[document,3]]){
      target.addEventListener(type,e=>check(e,target,phase),{capture:phase===1,signal:guard.signal});
    }
  }
  if(typeof FocusEvent==='function'){
    const old=document.activeElement;
    const synthetic=new FocusEvent('probe',{relatedTarget:b});
    let called=false;
    a.addEventListener('probe',e=>{called=e===synthetic&&!e.isTrusted&&e.relatedTarget===b;},{once:true});
    a.dispatchEvent(synthetic);
    if(!called||document.activeElement!==old||synthetic.view!==null||synthetic.detail!==0)bad++;
    for(const relatedTarget of [1,{},false,'a']){
      try{new FocusEvent('bad',{relatedTarget});bad++;}
      catch(error){if(!(error instanceof TypeError))bad++;}
    }
  }else bad++;
  report();
  return {
    handle(e){
      if(e.type==='input'||e.type==='change'){
        edits++;
        if(active()!=='A'||e.target!==a)bad++;
      }else{
        const token=code[e.type];
        if(!token||e.currentTarget!==e.target||e.isTrusted!==true)bad++;
        handlers+=e.target===a?token:token.toLowerCase();
      }
      report();
    },
    close(){guard.abort();clearTimeout(timer);},
  };
}
