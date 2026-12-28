function declarations(){
  const checks=[],log=(key,...values)=>checks.push([key,...values]);
  const error=fn=>{try{fn();return 'ok';}catch(e){return e.name;}};
  const node=document.createElement('div'), other=document.createElement('span');
  const style=node.style;
  const values=()=>[style.cssText,style.length,style.width,style.height,style.color,style.getPropertyPriority('width')];
  const list=()=>Array.from({length:style.length},(_,i)=>[style[i],style.item(i),style.getPropertyValue(style[i])]);
  log('new',style===node.style,style!==other.style,style instanceof CSSStyleDeclaration,
    style.parentRule,node.getAttribute('style'),values(),style.item(4),style[0]===undefined);
  style.setProperty('bad-property','x');
  style.removeProperty('height');
  log('missing',node.hasAttribute('style'),style.removeProperty('bad-property'));
  style.width='36px';
  style.height='21px';
  style.setProperty('COLOR','red');
  log('set',values(),list(),node.getAttribute('style'),style.getPropertyValue('Width'));
  style.setProperty('width','64px','IMPORTANT');
  log('important',values(),list(),style.getPropertyPriority('WIDTH'));
  style.setProperty('width','4px','urgent');
  style.setProperty('height','9px; color: blue');
  style.color='green !important';
  style.width='-3px';
  log('invalid',values(),node.getAttribute('style'));
  style.width='12px';
  log('priority-reset',values());
  log('remove',style.removeProperty('WiDtH'),style.removeProperty('width'),values(),list());
  style.setProperty('height','','nonsense');
  style.color=null;
  log('cleared',values(),node.getAttribute('style'));
  style.cssText='height:7px; width: 5px !important; width:9px; display: flex; bogus:wrong';
  log('block',values(),style.display,list(),node.getAttribute('style'));
  node.setAttribute('style','  width:11px;height: 3px;  color:blue');
  log('attribute',style===node.style,values(),node.getAttribute('style'));
  style.fontSize='16px';
  style['box-sizing']='border-box';
  style.backgroundColor='transparent';
  log('named',style.fontSize,style['font-size'],style.boxSizing,style['background-color'],list());
  node.removeAttribute('style');
  log('detached',style===node.style,values(),node.getAttribute('style'));
  node.style='margin: 1px 2px; padding-left: 7px;';
  log('shorthand',style.margin,style.marginLeft,style.paddingLeft,style.length,list());
  log('remove-short',style.removeProperty('margin'),style.cssText,list());
  style.cssText='';
  style.setProperty('--X','10px');
  style.setProperty('--x','"a;b"','important');
  log('custom',style.getPropertyValue('--X'),style.getPropertyValue('--x'),style.getPropertyPriority('--x'),list());
  style.setProperty('--x','bad; width: 90px;');
  log('separate',style.width,style.getPropertyValue('--x'),style.removeProperty('--X'));
  style.setProperty('--x',null);
  log('empty',values(),node.getAttribute('style'));
  style.cssText='width: 2px; height: 3px;';
  log('indices',0 in style,2 in style,style[2]===undefined,style.item(-1),style.item(4294967296),
    Reflect.set(style,'0','height'),style[0]);
  log('args',error(()=>style.item()),error(()=>style.getPropertyPriority()),error(()=>style.getPropertyValue()),
    error(()=>style.setProperty('width')),error(()=>style.removeProperty()),error(()=>style.setProperty(Symbol(),'1px')));
  log('errors',error(()=>new CSSStyleDeclaration()),error(()=>style.getPropertyValue.call(other,'height')),
    error(()=>style.setProperty('width',{toString(){throw new RangeError();}})),values());
  style.setProperty('width',{toString(){node.setAttribute('style','height: 24px;');return '11px';}});
  log('reentry',values(),other.style.length);
  const long='q'.repeat(8192);
  style.setProperty('--title',long);
  log('large',style.getPropertyValue('--title')===long,style.removeProperty('--title')===long,values());
  node.removeAttribute('style');
  log('final',style.length,style.item(0),node.hasAttribute('style'),style===node.style);
  return checks;
}

async function compareDom(change){
  const checks=declarations();
  const box=document.getElementById('box');
  const style=box.style,computed=getComputedStyle(box);
  const wait=async (name,expected)=>{
    for(let i=0;i<100;i++){
      await new Promise(done=>setTimeout(done,24));
      if(style.height!==expected+'px')continue;
      try{
        const rect=box.getBoundingClientRect();
        checks.push([name,box.style===style,style.height,style.getPropertyValue('height'),computed.height,rect.height]);
        return;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    throw Error('스타일 제출 대기 '+name);
  };
  await wait('initial-live',44);
  // 모바일에서만 렌더러 소유권 거부를 따로 검사한다.
  if(globalThis.spinon?.__internal?.commitDocumentBatch) {
    let refused=false;
    try {style.height='101px';}catch(e){if(e.name!=='InvalidStateError')throw e;refused=true;}
    if(!refused||style.height!=='44px')throw Error('렌더러 소유권');
  }
  let readonly=false;
  try {computed.height='101px';}catch(e){if(e.name!=='NoModificationAllowedError')throw e;readonly=true;}
  checks.push(['read-only',readonly,style.height]);
  change(true);
  await wait('updated-live',68);
  change(false);
  await wait('restored-live',44);
  return {checks};
}
