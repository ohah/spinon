// 마지막 이탈 전까지 기록을 메모리에만 쌓아 포커스 자체의 화면 효과를 관찰한다.
export function trace(show){
  const a=document.getElementById('a'),b=document.getElementById('b');
  const page=a.parentNode,guard=new AbortController();
  const key=el=>el===a?'A':el===b?'B':el==null?'-':'?';
  const one=selector=>{
    const list=document.querySelectorAll(selector),found=document.querySelector(selector);
    return list.length===(found?1:0)&&(!found||list[0]===found)?key(found):'?';
  };
  let subject='',ring='',inside='',bad=0,edits=0,calls=0,first;
  function observe(e){
    const entering=e.type==='focus'||e.type==='focusin';
    const next=entering?e.target:null;
    const within=entering||e.relatedTarget===a||e.relatedTarget===b;
    subject+=one(':focus');
    ring+=one(':focus-visible');
    inside+=page.matches(':focus-within')?'Y':'n';
    if(!first)first=document.querySelectorAll('input:focus');
    if(document.activeElement!==(next||document.body||document.documentElement)||
        page.querySelector('input:focus')!==next||
        a.closest('.page:focus-within')!==(within?page:null)||
        a.matches(':focus-within')!==(next===a)||b.matches(':focus-within')!==(next===b)||
        document.querySelector('input:focus ~ .ring')!==(next?page.querySelector('.ring'):null))bad++;
    if(e.type==='focusout'&&!e.relatedTarget){
      if(first.length!==1||first[0]!==a)bad++;
      // React는 focusout의 버블 단계에서 앱 처리기를 실행한다.
      setTimeout(()=>{
        if(!guard.signal.aborted)show({subject,ring,inside,state:[calls,edits,bad].join(' ')});
      },0);
    }
  }
  for(const type of ['focus','focusin','blur','focusout']){
    document.addEventListener(type,observe,{capture:true,signal:guard.signal});
  }
  return {
    handle(e){
      if(e.type==='input'||e.type==='change'){
        edits++;
        if(!a.matches(':focus')||!a.matches(':focus-visible'))bad++;
      }else calls++;
    },
    close(){guard.abort();},
  };
}
