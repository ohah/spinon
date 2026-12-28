async function compareDom(change) {
  const checks=[];
  const box=document.getElementById('box');
  const types=['content-box','border-box','device-pixel-content-box'];
  const values=entry=>{
    const one=list=>[list.length,list[0] instanceof ResizeObserverSize,list[0].inlineSize,list[0].blockSize];
    return [entry.target===box,one(entry.contentBoxSize),one(entry.borderBoxSize),one(entry.devicePixelContentBoxSize)];
  };
  const calls=types.map(()=>[]);
  const observers=types.map((kind,i)=>new ResizeObserver(entries=>{
    const [entry]=entries;
    calls[i].push([entries.length,...values(entry)]);
  }));
  const once=()=>new Promise((resolve,reject)=>{
    const watch=new ResizeObserver(([entry])=>{
      watch.disconnect();
      clearTimeout(timer);
      resolve(entry);
    });
    const timer=setTimeout(()=>{watch.disconnect();reject(Error('크기 대기'));},2500);
    watch.observe(box,{box:'device-pixel-content-box'});
  });
  const attempt=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  try{
    observers.forEach((o,i)=>o.observe(box,{box:types[i]}));
    checks.push(['종류',attempt(()=>observers[2].observe(box,{box:'invalid'}))]);
    for(const [step,next] of [['처음',false],['이동',true],['복원',false]]){
      if(step!=='처음')change(next);
      for(let n=0;;n++){
        if(n===100)throw Error('제출 대기');
        await new Promise(done=>setTimeout(done,24));
        try{if(box.getBoundingClientRect().x===(next?2:0))break;}
        catch(e){if(e.name!=='InvalidStateError')throw e;}
      }
      const entry=await once();
      checks.push([step+' 내용',entry.contentRect.x,entry.contentRect.y,entry.contentRect.width,entry.contentRect.height]);
      checks.push([step+' 상자',...values(entry)]);
      checks.push([step+' 위치',box.getBoundingClientRect().x,box.getBoundingClientRect().width]);
      for(let i=0;i<3;i++)checks.push([step+' '+types[i],calls[i].length,calls[i].at(-1)]);
    }
    observers[2].observe(box,{box:'border-box'});
    await once();
    checks.push(['재등록',calls[2].length,calls[2].at(-1)]);
    observers[2].unobserve(box);
    await once();
    checks.push(['해제',...calls.map(c=>c.length)]);
    return {checks};
  } finally {for(const observer of observers)observer.disconnect();}
}
