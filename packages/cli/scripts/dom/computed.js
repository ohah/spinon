async function compareDom(change) {
  const checks=[];
  const box=document.getElementById('box'), style=getComputedStyle(box);
  const error=fn=>{try{fn();return 'ok';}catch(e){return e.name;}};
  const read=(key,css)=>[style[key],style[css],style.getPropertyValue(css.toUpperCase())];
  const edges=(group,border=group==='border')=>{
    const edge=side=>read(group+side+(border?'Width':''),
      group+(side?'-'+side.toLowerCase():'')+(border?'-width':''));
    return ['','Top','Right','Bottom','Left'].map(edge);
  };
  const sample=()=>[
    ['margin',...edges('margin')],
    ['padding',...edges('padding')],
    ['border',...edges('border')],
    ['background',...read('backgroundColor','background-color'),style.color],
    ['opacity',...read('opacity','opacity'),style.visibility],
    ['overflow',style.overflow,...read('overflowX','overflow-x'),...read('overflowY','overflow-y')],
    ['inline',box.style.padding,box.style.borderLeftWidth,box.style.opacity,style.getPropertyPriority('opacity')],
    ['same',style!==getComputedStyle(box),style.margin===getComputedStyle(box).margin,style.width,style.height],
  ];
  const collect=async(name,label)=>{
    for(let i=0;i<100;i++){
      await new Promise(done=>setTimeout(done,24));
      if(box.className!==name) continue;
      try{
        const rows=sample();
        for(const [property,...values] of rows) checks.push([label+'-'+property,...values]);
        return;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    throw Error('제출 대기 '+label);
  };
  await collect('start','initial');
  checks.push(['write',error(()=>style.paddingLeft='2px'),error(()=>style.borderWidth='3px'),
    error(()=>style.removeProperty('margin')),error(()=>style.setProperty('background-color','red'))]);
  checks.push(['receiver',error(()=>style.getPropertyValue.call({},'opacity')),
    error(()=>style.removeProperty.call({},'padding'))]);
  const detached=getComputedStyle(document.createElement('div'));
  checks.push(['detached',detached.margin,detached.borderTopWidth,detached.visibility,
    detached.overflow,detached.backgroundColor,detached.opacity]);
  change(true);
  await collect('next','updated');
  change(false);
  await collect('start','restored');
  return {checks};
}
