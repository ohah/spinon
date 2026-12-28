async function compareDom(change) {
  const checks=[];
  const box=document.getElementById('box'),child=document.getElementById('one');
  const samples=['','   ','5PX','-0%','-.4px 2px','1px 2% 3px','1e2px 0px 2px 3%','5%2px',
    '1px/**/2px','0','1em','calc(1px + 2px)','4px,','1px 2px 3px 4px 5px','1px2px','2.5%','2px 3',Symbol('값')];
  samples.forEach((rootMargin,i)=>{
    try {
      const observer=new IntersectionObserver(()=>{},{rootMargin});
      checks.push(['문법 '+i,observer.rootMargin]);
      observer.disconnect();
    } catch(e) { checks.push(['문법 '+i,e.name,e.code??0]); }
  });
  const margins=['0px','0px 0px 0px 64px','0px 0px 0px -40px','0px 0px 0px -41px',
    '-16px 0px 0px 8px','-64px 0px 0px 0px','-65px 0px 0px 0px','100%'];
  function read(rootMargin) {
    return new Promise((resolve,reject)=>{
      const observer=new IntersectionObserver(entries=>{
        observer.disconnect();
        clearTimeout(timer);
        if(entries.length!==2||entries[0].target!==box||entries[1].target!==child){
          reject(Error('관찰 순서'));return;
        }
        resolve(entries);
      },{rootMargin,threshold:[0,0.5,1]});
      const timer=setTimeout(()=>{observer.disconnect();reject(Error('교차 대기'));},2500);
      observer.observe(box);
      observer.observe(child);
    });
  }
  function record({boundingClientRect:b,intersectionRect:r,isIntersecting,intersectionRatio}){
    return [b.x,b.y,b.width,b.height,r.x,r.y,r.width,r.height,isIntersecting,intersectionRatio];
  }
  for(const [step,next] of [['처음',false],['이동',true],['복원',false]]){
    if(step!=='처음')change(next);
    for(let n=0;;n++){
      if(n===80)throw Error('제출 대기');
      await new Promise(done=>setTimeout(done,24));
      try { if(box.getBoundingClientRect().x===(next?16:-24))break; }
      catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    const list=next?margins.slice().reverse():margins;
    const entries=await Promise.all(list.map(read));
    const base=entries[list.indexOf('0px')][0].rootBounds;
    for(let i=0;i<list.length;i++){
      const e=entries[i],r=e[0].rootBounds;
      const diff=(a,b)=>Math.round((a-b)*100)/100;
      const root=list[i]==='100%'?
        [diff(r.x,-base.width),diff(r.y,-base.height),diff(r.width,3*base.width),diff(r.height,3*base.height)]:
        [r.x,r.y,diff(r.width,base.width),diff(r.height,base.height)];
      checks.push([step+' '+list[i],root,...e.map(record)]);
    }
  }
  return {checks};
}
