async function compareDom(change) {
  const checks=[];
  const box=document.getElementById('box'),style=getComputedStyle(box);
  const names=['z-index','cursor','pointer-events','isolation','direction','writing-mode',
    'text-align','text-transform','text-overflow','word-break','line-break','overflow-wrap',
    'white-space-collapse','text-wrap-mode','text-decoration-style','font-style','font-weight',
    'flex-direction','flex-wrap','object-fit','border-top-style','border-right-style',
    'border-bottom-style','border-left-style'];
  const camel=name=>name.replace(/-([a-z])/g,(_,c)=>c.toUpperCase());
  const attempt=fn=>{try{return fn();}catch(e){return e.name;}};
  const capture=()=>{
    const list=Array.from(style).filter(n=>names.includes(n));
    return [
      ['개별',...names.map(n=>style.getPropertyValue(n))],
      ['대문자',...names.map(n=>style.getPropertyValue(n.toUpperCase()))],
      ['JS',...names.map(n=>style[camel(n)])],
      ['하이픈',...names.map(n=>style[n])],
      ['열거',list.length,...list],
      ['우선순위',names.every(n=>style.getPropertyPriority(n)==='')],
      ['축약',style.borderStyle,style.getPropertyValue('border-style'),Array.from(style).includes('border-style')],
      ['쓰기',attempt(()=>style.zIndex='1'),attempt(()=>style.setProperty('pointer-events','none')),style.zIndex],
      ['없음',style.getPropertyValue('missing'),style.getPropertyValue('pointerEvents')],
    ];
  };
  for(const [label,next] of [['처음',false],['변경',true],['복원',false]]){
    if(label!=='처음')change(next);
    for(let n=0;;n++){
      if(n===100)throw Error('제출 대기');
      await new Promise(done=>setTimeout(done,24));
      if(box.className!==(next?'next':'start'))continue;
      try {
        const rows=capture();
        for(const [key,...values] of rows)checks.push([label+' '+key,...values]);
        break;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
  }
  const detached=getComputedStyle(document.createElement('div'));
  checks.push(['분리',detached.length,detached.borderStyle,detached.zIndex,detached.pointerEvents]);
  return {checks};
}
