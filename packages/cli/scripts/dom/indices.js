async function compareDom(change) {
  const checks=[];
  const box=document.getElementById('box'),style=getComputedStyle(box);
  const properties=new Set(['display','position','box-sizing','width','height','font-size','color',
    'background-color','opacity','visibility','overflow','overflow-x','overflow-y',
    'margin','padding','border-width']);
  for(const side of ['left','right','top','bottom']){
    properties.add('margin-'+side);
    properties.add('padding-'+side);
    properties.add('border-'+side+'-width');
  }
  const attempt=fn=>{try{return fn();}catch(e){return e.name;}};
  const capture=()=>{
    const names=Array.from(style);
    const indices=names.flatMap((name,i)=>properties.has(name)?[i]:[]);
    const keys=Object.keys(style).filter(key=>/^(0|[1-9]\d*)$/.test(key));
    const same=indices.every(i=>style.item(i)===style[i]&&style[i]===names[i]&&i in style);
    const descriptors=indices.every(i=>{
      const d=Object.getOwnPropertyDescriptor(style,String(i));
      return d&&d.value===names[i]&&!d.writable&&d.configurable&&d.enumerable;
    });
    const list=[];
    for(const name of style)if(properties.has(name))list.push(name);
    return [
      ['이름',...indices.map(i=>names[i])],
      ['값',...indices.map(i=>style.getPropertyValue(style.item(i)))],
      ['순회',list.length,list.join(' ')],
      ['일치',same,descriptors,names.length===style.length,keys.length===style.length,
        indices.every(i=>keys[i]===String(i)),style.item(4294967296)===names[0]],
      ['범위',style.item(-1),style.item(style.length),style[style.length]===undefined,
        style.length in style,'01' in style,style[-1]===undefined],
      ['축약',style.margin,style.padding,style.borderWidth,style.overflow],
      ['쓰기',Reflect.set(style,'0','test'),Reflect.deleteProperty(style,'0'),
        Reflect.defineProperty(style,'0',{value:'test'}),style[0]===names[0],
        attempt(()=>style.setProperty('padding','2px'))],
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
  checks.push(['인수',attempt(()=>style.item()),attempt(()=>style.item(Symbol())),
    attempt(()=>style.item.call({},0)),attempt(()=>Object.getOwnPropertyDescriptor(CSSStyleDeclaration.prototype,'length').get.call({}))]);
  const node=document.createElement('div'),detached=getComputedStyle(node);
  checks.push(['분리',detached.length,detached.item(0),detached[0]===undefined,0 in detached,Array.from(detached).length]);
  const inline=node.style;
  inline.setProperty('width','24px');
  inline.setProperty('color','red');
  checks.push(['인라인',...Array.from(inline),inline.length,inline===node.style]);
  const iterator=inline[Symbol.iterator]();
  checks.push(['첫째',iterator.next().value,inline.item(1)]);
  inline.removeProperty('width');
  checks.push(['제거',iterator.next().done,inline[0],inline.item(1),inline.length]);
  checks.push(['구별',inline!==detached,style!==getComputedStyle(box),detached.length,inline.color]);
  return {checks};
}
