import {createMemoryRouter} from '@spinon/router';
import {routeLink} from '@spinon/router/svelte';

// 세 프레임워크가 같은 메모리 기록과 링크 동작을 직접 사용한다.
export function trace(show){
  const router=createMemoryRouter({routes:['/','/news']});
  const visit=routeLink(router,'/news');
  const guard=new AbortController(),signal=guard.signal;
  const link=document.getElementById('visit'),back=document.getElementById('back');
  let step=0,events='',calls=0,moves=0,active,scheduled=false;
  router.subscribe(()=>moves++);
  const report=()=>show(['Log',step,events||'-',calls,router.current().href,moves,+router.canBack()].join(' '));
  function later(){
    if(scheduled)return;
    scheduled=true;
    setTimeout(()=>{
      if(active)events+=active.currentTarget===null&&active.eventPhase===0&&
        active.composedPath().length===0&&active.isTrusted?'F':'?';
      active=null;
      scheduled=false;
      if(++step===6)guard.abort();
      report();
      events='';
    },40);
  }
  document.addEventListener('click',event=>{
    active=event;
    events+=event.isTrusted&&event.eventPhase===1&&event.currentTarget===document&&
      event.composedPath()[0]===event.target?'C':'?';
    if(step===0)event.preventDefault();
    later();
  },{capture:true,signal});
  document.addEventListener('click',event=>{
    if(step===1)event.preventDefault();
  },{capture:true,passive:true,signal});
  link.addEventListener('click',event=>{
    if(step!==3)return;
    events+=event===active&&event.eventPhase===2?'S':'?';
    event.preventDefault();
    event.stopImmediatePropagation();
  },{capture:true,signal});
  document.addEventListener('click',event=>{
    events+=event===active&&event.eventPhase===3?(event.defaultPrevented?'X':'D'):'?';
  },{signal});
  report();
  function receive(event,target){
    calls++;
    const raw=event?.nativeEvent??event;
    if(step>=6)active=raw;
    const ok=raw&&raw===active&&event.currentTarget===target&&event.target===target&&
      raw.type==='click'&&raw.bubbles&&raw.cancelable&&raw.composed&&raw.isTrusted;
    events+=ok?(event.defaultPrevented?'P':'A'):'M';
    if(target===link)visit(event);
    else if(step===2){
      event?.stopPropagation();
      router.back();
    }else event?.preventDefault();
    later();
  }
  return {link:event=>receive(event,link),back:event=>receive(event,back),
    close(){guard.abort();router.close();}};
}
