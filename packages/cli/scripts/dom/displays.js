async function compareDom(change) {
  const ids=['box','badge','row','cell','hidden','empty'];
  const items=ids.map(id=>document.getElementById(id));
  const styles=items.map(e=>getComputedStyle(e));
  const checks=[];
  for(const [name,next] of [['처음',false],['변경',true],['복원',false]]){
    if(name!=='처음')change(next);
    for(let n=0;;n++){
      if(n===100)throw Error('제출 대기');
      await new Promise(done=>setTimeout(done,24));
      if(items[0].className!==(next?'next':'start'))continue;
      try{
        const rows=styles.map((style,i)=>[name+' '+ids[i],style.display,style.getPropertyValue('DISPLAY'),
          getComputedStyle(items[i]).display,style.fontSize,style.color,Array.from(style).includes('display')]);
        checks.push(...rows);
        break;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
  }
  const detached=getComputedStyle(document.createElement('span'));
  checks.push(['분리',detached.length,detached.display]);
  return {checks};
}
