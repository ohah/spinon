function compareDom(){
  const checks=[],trace=[];
  const log=(name,...args)=>checks.push([name,...args]);
  const error=fn=>{try{fn();return 'ok';}catch(e){return e.name;}};
  const app=document.getElementById('app');
  const nodes=[app,app.parentNode,app.parentNode.parentNode,document,globalThis];
  const ids=['app','body','html','doc','global'];
  const label=node=>ids[nodes.indexOf(node)]??'?';
  const type='spinon-event';
  const listen=(node,options)=>node.addEventListener(type,function(e){
    trace.push([label(this),label(e.currentTarget),label(e.target),e.eventPhase,e.composedPath().map(label)]);
  },options);
  const abort=new AbortController();
  for(const node of nodes) {
    listen(node,{signal:abort.signal});
    listen(node,{capture:true,signal:abort.signal});
  }
  log('types',document instanceof EventTarget,app instanceof EventTarget,app instanceof Node,
      Event.NONE,Event.CAPTURING_PHASE,Event.AT_TARGET,Event.BUBBLING_PHASE);
  const event=new Event(type,{bubbles:true,cancelable:true,composed:true});
  log('initial',event.eventPhase,event.currentTarget,event.target,event.isTrusted,event.composedPath());
  log('dispatch',app.dispatchEvent(event),trace.splice(0));
  log('after',event.target===app,event.currentTarget,event.eventPhase,event.composedPath(),event.defaultPrevented);
  app.dispatchEvent(new Event(type));
  log('nonbubble',trace.splice(0));
  abort.abort();
  log('abort',app.dispatchEvent(event),trace.splice(0));
  const a=document.createElement('div'),b=document.createElement('div');
  const leaf=document.createTextNode('child');
  a.appendChild(leaf);
  nodes.push(a,b,leaf);ids.push('a','b','text');
  const tick=()=>new Event('tick',{bubbles:true,cancelable:true});
  a.addEventListener('tick',e=>{
    trace.push('capture');
    b.appendChild(leaf);
    a.addEventListener('tick',()=>trace.push('late-parent'));
    e.composedPath().pop();
  },true);
  a.addEventListener('tick',()=>trace.push('old'));
  b.addEventListener('tick',()=>trace.push('new'));
  const removed=()=>trace.push('removed');
  leaf.addEventListener('tick',function(e){
    trace.push([e.composedPath().map(label),e.eventPhase,this===leaf,error(()=>a.dispatchEvent(e))]);
    leaf.removeEventListener('tick',removed);
    leaf.addEventListener('tick',()=>trace.push('later'));
    e.preventDefault();
  },{once:true});
  leaf.addEventListener('tick',removed);
  const change=tick();
  log('moved',leaf.dispatchEvent(change),trace.splice(0),change.defaultPrevented,change.target===leaf);
  log('again',leaf.dispatchEvent(change),trace.splice(0),change.target===leaf);
  log('retarget',b.dispatchEvent(change),trace.splice(0),change.target===b);
  const stop=new AbortController();
  function action(e){trace.push(e.eventPhase);e.stopPropagation();}
  b.addEventListener('stop',action,{capture:true,signal:stop.signal});
  b.addEventListener('stop',action,true);
  b.addEventListener('stop',()=>trace.push('sibling'),{capture:true,signal:stop.signal});
  leaf.addEventListener('stop',()=>trace.push('target'));
  leaf.dispatchEvent(new Event('stop',{bubbles:true}));
  log('stop',trace.splice(0));
  stop.abort();
  leaf.dispatchEvent(new Event('stop',{bubbles:true}));
  log('stop-abort',trace.splice(0));
  leaf.addEventListener('same',action,true);
  leaf.addEventListener('same',()=>trace.push('bubble'));
  leaf.dispatchEvent(new Event('same',{bubbles:true}));
  log('same-target',trace.splice(0));
  const listener={handleEvent(e){trace.push([this===listener,e.currentTarget===leaf]);e.preventDefault();e.stopImmediatePropagation();}};
  leaf.addEventListener('passive',listener,{passive:true});
  leaf.addEventListener('passive',()=>trace.push('skip'));
  log('passive',leaf.dispatchEvent(new Event('passive',{cancelable:true})),trace.splice(0));
  leaf.removeEventListener('passive',listener,true);
  listener.handleEvent=()=>trace.push('replaced');
  leaf.dispatchEvent(new Event('passive'));
  log('capture-match',trace.splice(0));
  leaf.addEventListener('nested',()=>{trace.push('once');leaf.dispatchEvent(new Event('nested'));},{once:true});
  leaf.addEventListener('nested',()=>trace.push('next'));
  leaf.dispatchEvent(new Event('nested'));
  log('nested',trace.splice(0));
  const cancel=new AbortController();
  leaf.addEventListener('guard',()=>{trace.push('start');cancel.abort();});
  leaf.addEventListener('guard',()=>trace.push('removed'),{signal:cancel.signal});
  leaf.dispatchEvent(new Event('guard'));
  log('guard',trace.splice(0));
  log('errors',error(()=>app.dispatchEvent({})),error(()=>app.addEventListener('x',5)),
      error(()=>EventTarget.prototype.dispatchEvent.call({},event)),error(()=>leaf.removeEventListener()));
  return {checks,later(){
    leaf.dispatchEvent(tick());
    log('later',trace.splice(0),leaf.parentNode===b);
  }};
}
