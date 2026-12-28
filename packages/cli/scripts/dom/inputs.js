function compareDom(){
  const checks=[],trace=[];
  const log=(name,...args)=>checks.push([name,...args]);
  const error=fn=>{try{fn();return 'ok';}catch(e){return e.name;}};
  const kind=e=>Object.prototype.toString.call(e);
  const parent=document.createElement('div'),child=document.createElement('button');
  parent.appendChild(child);
  const label=t=>t===parent?'parent':t===child?'child':t===null?null:'other';
  const base=e=>[e.type,e.bubbles,e.cancelable,e.composed,e.isTrusted,e.detail,
    e.view===globalThis,e.view===null,e.which,e.sourceCapabilities===null];
  const flags=e=>[e.altKey,e.ctrlKey,e.metaKey,e.shiftKey,
    ...['Alt','Control','Meta','Shift','AltGraph','CapsLock','Fn','NumLock','ScrollLock',
      'Symbol','ctrlKey','control','Other','constructor'].map(k=>e.getModifierState(k))];
  const key=e=>[e.key,e.code,e.keyCode,e.charCode,e.location,e.repeat,e.isComposing,e.which];
  const mouse=e=>[e.clientX,e.clientY,e.x,e.y,e.pageX,e.pageY,e.screenX,e.screenY,e.offsetX,e.offsetY,
    e.movementX,e.movementY,e.button,e.buttons,e.which,label(e.relatedTarget)];
  const pen=e=>[e.pointerId,e.pointerType,e.isPrimary,e.width,e.height,e.pressure,e.tangentialPressure,
    e.tiltX,e.tiltY,e.twist,e.persistentDeviceId,Number(e.altitudeAngle.toFixed(9)),Number(e.azimuthAngle.toFixed(9))];
  const types=[UIEvent,KeyboardEvent,MouseEvent,PointerEvent];
  for(const C of types){
    const e=new C('a');
    log('type-'+C.name,C.length,kind(e),e instanceof Event,types.map(T=>e instanceof T),base(e));
    const names=[];
    new C('read',new Proxy({}, {get(o,k){names.push(k);}}));
    log('reads-'+C.name,names);
    log('errors-'+C.name,error(()=>new C()),error(()=>C('x')),error(()=>new C('x',3)),
      error(()=>new C(Symbol())),error(()=>new C('x',{view:{}})),
      error(()=>new C('x',{get detail(){throw new RangeError();}})));
  }
  log('ui',base(new UIEvent('focus',{detail:4294967301,view:globalThis,cancelable:true,isTrusted:true})));
  const input={key:'한',code:'KeyG',ctrlKey:1,shiftKey:true,location:2,repeat:true,isComposing:true,
    bubbles:true,cancelable:true,composed:true,keyCode:229,charCode:0,isTrusted:true,modifierCapsLock:true};
  const down=new KeyboardEvent('keydown',input);
  input.key='가';
  input.ctrlKey=false;
  log('keyboard',base(down),key(down),flags(down),Reflect.set(down,'key','x'),Reflect.set(down,'isTrusted',true));
  log('keyboard-default',key(new KeyboardEvent('keyup',null)),flags(new KeyboardEvent('keyup')));
  log('keyboard-const',...[ 'STANDARD','LEFT','RIGHT','NUMPAD' ].map(k=>[KeyboardEvent['DOM_KEY_LOCATION_'+k],down['DOM_KEY_LOCATION_'+k]]));
  log('keyboard-location',...[0,1,2,3,-1].map(location=>key(new KeyboardEvent('keypress',
    {location,key:null,code:5,keyCode:13,charCode:65}))));
  log('keyboard-modifiers',flags(new KeyboardEvent('keyup',{altKey:true,modifierFn:true,modifierAltGraph:true,
    modifierNumLock:true,modifierScrollLock:true,modifierSymbol:true,metaKey:true})));
  const point={button:2,buttons:5,clientX:-3.75,clientY:5.625,screenX:-1.25,screenY:4.875,
    movementX:-3.6,movementY:2.9,relatedTarget:parent,shiftKey:true,altKey:true,modifierNumLock:true};
  const m=new MouseEvent('mousedown',point);
  log('mouse-default',mouse(new MouseEvent('mousedown')));
  log('mouse',base(m),mouse(m),flags(m),Reflect.set(m,'clientX',900));
  log('mouse-move',mouse(new MouseEvent('mousemove',point)));
  log('mouse-wrap',mouse(new MouseEvent('mouseup',{button:65537,buttons:-1})));
  const stylus={...point,relatedTarget:null,pointerId:12,pointerType:'pen',isPrimary:true,pressure:0.34,
    width:1.75,height:2.25,tangentialPressure:-0.4,tiltX:37,tiltY:-18,twist:149,persistentDeviceId:32,
    bubbles:true,cancelable:true,composed:true,isTrusted:true};
  const move=new PointerEvent('pointermove',stylus);
  stylus.clientX=1024;
  log('pointer-default',pen(new PointerEvent('pointerup')),mouse(new PointerEvent('pointerup')));
  log('pen',base(move),mouse(move),pen(move),flags(move),Reflect.set(move,'pointerId',1));
  const touch=new PointerEvent('pointerdown',{...point,button:-1,pointerType:'touch',pointerId:-2,pressure:0.5});
  log('touch',pen(touch),mouse(touch));
  log('pointer-coords',...['pointerdown','pointerup','click','auxclick','contextmenu'].map(t=>mouse(new PointerEvent(t,point))));
  log('angles',...[{tiltX:90},{tiltY:-90},{tiltX:-10,tiltY:30},{altitudeAngle:.6,azimuthAngle:.3},
    {tiltX:12,tiltY:3,altitudeAngle:.6,azimuthAngle:.3}].map(o=>pen(new PointerEvent('pointermove',o))));
  const predicted=[move,touch];
  const source=new PointerEvent('pointermove',{predictedEvents:predicted});
  predicted.pop();
  const saved=source.getPredictedEvents();
  saved.pop();
  log('predicted',saved.length,source.getPredictedEvents()!==saved,
    source.getPredictedEvents().map(x=>[x===move,x===touch]));
  const points=[touch,move];
  const batch=new PointerEvent('pointermove',{coalescedEvents:points,predictedEvents:new Set([touch,move])});
  points.length=0;
  const received=batch.getCoalescedEvents();
  received.reverse();
  log('coalesced',received!==batch.getCoalescedEvents(),received.map(e=>e.pointerId),
    batch.getCoalescedEvents().map(e=>[e===touch,e===move]),batch.getPredictedEvents().map(e=>e.pointerId),
    error(()=>batch.getCoalescedEvents.call(m)),error(()=>new PointerEvent('x',{coalescedEvents:[down]})));
  const disguised=new KeyboardEvent('keydown',{key:'k',ctrlKey:true});
  Object.defineProperty(disguised,'key',{value:'shadow'});
  Object.defineProperty(disguised,'ctrlKey',{value:false});
  const original=Object.getOwnPropertyDescriptor(KeyboardEvent.prototype,'key').get;
  log('shadow',disguised.key,original.call(disguised),disguised.ctrlKey,disguised.getModifierState('Control'));
  log('bad-key',error(()=>new KeyboardEvent('x',{key:Symbol()})),error(()=>new KeyboardEvent('x',{keyCode:1n})),
    error(()=>down.getModifierState()),error(()=>down.getModifierState.call(m,'Shift')),
    error(()=>Object.getOwnPropertyDescriptor(KeyboardEvent.prototype,'key').get.call({})));
  log('bad-mouse',error(()=>new MouseEvent('x',{clientX:NaN})),error(()=>new MouseEvent('x',{relatedTarget:{}})),
    error(()=>Object.getOwnPropertyDescriptor(MouseEvent.prototype,'clientX').get.call(down)));
  log('bad-pointer',...[{predictedEvents:[m]},{coalescedEvents:null},{height:NaN},{pressure:Infinity},
    {pointerType:Symbol()},{get twist(){throw new RangeError();}}].map(o=>error(()=>new PointerEvent('x',o))),
    error(()=>source.getPredictedEvents.call(m)));
  const state=e=>[label(e.target),label(e.currentTarget),e.eventPhase,e.defaultPrevented,e.isTrusted,e.composedPath().map(label)];
  const stop=new AbortController();
  for(const e of [down,move]){
    const opts={signal:stop.signal};
    parent.addEventListener(e.type,x=>{
      trace.push(['capture',x===e,state(x),x instanceof KeyboardEvent?key(x):pen(x)]);
    },{...opts,capture:true});
    child.addEventListener(e.type,x=>{
      x.preventDefault();
      trace.push(['passive',state(x)]);
    },{...opts,passive:true});
    child.addEventListener(e.type,x=>{
      x.preventDefault();
      trace.push(['target',state(x),error(()=>parent.dispatchEvent(x))]);
    },{...opts,once:true});
    parent.addEventListener(e.type,x=>trace.push(['bubble',state(x)]),opts);
    log('dispatch-'+e.type,child.dispatchEvent(e),trace.splice(0),state(e));
  }
  stop.abort();
  return {checks,later(){
    log('later-key',parent.dispatchEvent(down),trace.splice(0),state(down),key(down));
    log('later-pen',parent.dispatchEvent(move),trace.splice(0),state(move),pen(move),mouse(move));
  }};
}
