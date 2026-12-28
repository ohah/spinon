async function compareDom(change) {
  const checks=[];
  const error=fn=>{try {fn();return 'ok';} catch(e){return e.name;}};
  const box=document.getElementById('box');
  const detached=document.createElement('div');
  const rect=r=>[r.x,r.y,r.width,r.height,r.left,r.top,r.right,r.bottom];
  const computed=s=>[s.display,s.position,s.boxSizing,s.fontSize,s.color,s.width,s.height];
  const wait=async (name,read)=>{
    for(let i=0;i<80;i++){
      await new Promise(done=>setTimeout(done,24));
      if(box.className!==name) continue;
      try {return read();} catch(e) {if(e.name!=='InvalidStateError') throw e;}
    }
    throw Error('제출 대기 '+name);
  };
  const style=getComputedStyle(box);
  const readRect=element=>{
    try {return element.getBoundingClientRect();}
    catch(e){if(e.name==='InvalidStateError') throw e; throw Error(element.id+' '+e.name+' '+e.message);}
  };
  const sample=()=> {
    const r=readRect(box);
    return {r,values:computed(style),
      byName:['display','POSITION','box-sizing','font-size','color','width','height','bogus'].map(n=>style.getPropertyValue(n)),
      hidden:rect(readRect(document.getElementById('hidden'))),
      empty:rect(readRect(document.getElementById('empty')))};
  };
  const initial=await wait('start',sample);
  checks.push(['initial',rect(initial.r)],['style',initial.values],['properties',initial.byName],
    ['hidden',initial.hidden],['empty',initial.empty],
    ['objects',initial.r instanceof DOMRect,initial.r instanceof DOMRectReadOnly,
      style instanceof CSSStyleDeclaration,style!==getComputedStyle(box)],
    ['json',rect(initial.r.toJSON())],['readonly',error(()=>{style.color='red';}),error(()=>style.setProperty('display','none')),error(()=>style.removeProperty('color'))],
    ['receiver',error(()=>Element.prototype.getBoundingClientRect.call({})),error(()=>getComputedStyle({})),error(()=>getComputedStyle())],
    ['detached',rect(detached.getBoundingClientRect()),getComputedStyle(detached).color]);
  change(true);
  const updated=await wait('next',sample);
  checks.push(['updated',rect(updated.r)],['live',updated.values],['next-names',updated.byName],
    ['previous',rect(initial.r)],['new',updated.r!==initial.r]);
  updated.r.x=123;
  updated.r.width=-20;
  checks.push(['modified',rect(updated.r)]);
  change(false);
  const final=await wait('start',sample);
  checks.push(['restored',rect(final.r),final.values]);
  return {checks};
}
