async function compareDom(change) {
  const byId=id=>document.getElementById(id);
  const box=byId('box'),inner=byId('inner'),child=byId('one');
  const detached=document.createElement('div');
  const checks=[];
  const rect=r=>[r.x,r.y,r.width,r.height];
  const values=(entry,viewport=false)=>[entry.target.id||'',viewport?null:rect(entry.rootBounds),
    rect(entry.boundingClientRect),rect(entry.intersectionRect),entry.isIntersecting,entry.intersectionRatio];
  const read=(root,rootMargin,targets)=>new Promise((resolve,reject)=>{
    const observer=new IntersectionObserver(entries=>{
      clearTimeout(timer);
      observer.disconnect();
      if(observer.root!==root||entries.length!==targets.length||entries.some((e,i)=>e.target!==targets[i])){
        reject(Error('대상 순서'));return;
      }
      resolve(entries.map(e=>values(e,root===document||root===null)));
    },{root,rootMargin,threshold:[0,0.5,1]});
    const timer=setTimeout(()=>{observer.disconnect();reject(Error('지정 루트 대기 '+rootMargin));},3500);
    for(const target of targets)observer.observe(target);
  });
  const error=root=>{try{new IntersectionObserver(()=>{},{root});return '성공';}catch(e){return e.name;}};
  checks.push(['잘못된 루트',error({}),error(document.createTextNode('가')),error(1)]);
  const log=[];
  const live=new IntersectionObserver(entries=>log.push(...entries.map(e=>e.intersectionRatio)),
    {root:inner,threshold:[0,0.5,1]});
  live.observe(child);
  try {
    for(const [step,next] of [['처음',false],['이동',true],['복원',false]]) {
      if(step!=='처음')change(next);
      for(let n=0;;n++){
        if(n===100)throw Error('제출 대기');
        await new Promise(done=>setTimeout(done,24));
        try{if(box.getBoundingClientRect().x===(next?16:-48))break;}
        catch(e){if(e.name!=='InvalidStateError')throw e;}
      }
      const groups=[
        ['바깥',box,'0px',[child,inner]],
        ['확장',box,'8px',[inner,child]],
        ['비율',box,'25%',[child]],
        ['안쪽',inner,'0px',[child]],
        ['안쪽 확장',inner,'8px',[child]],
        ['접촉',inner,next?'0px -64px 0px 0px':'0px 8px 0px -104px',[child]],
        ['분리',inner,next?'0px -65px 0px 0px':'0px 8px 0px -105px',[child]],
        ['루트 밖',inner,'0px',[box,inner,detached]],
        ['숨김',box,'0px',[byId('three')]],
        ['문서',document,'0px',[child]],
        ['화면',null,'0px',[child]],
      ];
      const results=await Promise.all(groups.map(([,root,margin,targets])=>read(root,margin,targets)));
      for(let i=0;i<groups.length;i++)checks.push([step+' '+groups[i][0],...results[i]]);
      checks.push([step+' 연속',log.slice()]);
    }
  }finally{live.disconnect();}
  return {checks};
}
