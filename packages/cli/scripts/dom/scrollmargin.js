async function compareDom(change) {
  const byId=id=>document.getElementById(id);
  const outer=byId('box'),inner=byId('inner'),child=byId('one');
  const checks=[];
  const rect=r=>[r.x,r.y,r.width,r.height];
  const read=(root,scrollMargin,rootMargin='0px',target=child)=>new Promise((resolve,reject)=>{
    const watch=new IntersectionObserver(entries=>{
      clearTimeout(timer);
      watch.disconnect();
      if(watch.root!==root||entries.length!==1||entries[0].target!==target){
        reject(Error('대상 오류'));return;
      }
      const [e]=entries;
      resolve([watch.scrollMargin,root&&root!==document?rect(e.rootBounds):null,
        rect(e.boundingClientRect),rect(e.intersectionRect),e.isIntersecting,e.intersectionRatio]);
    },{root,rootMargin,scrollMargin,threshold:[0,0.5,1]});
    const timer=setTimeout(()=>{watch.disconnect();reject(Error('스크롤 여백 '+scrollMargin));},4200);
    watch.observe(target);
  });
  const parse=scrollMargin=>{
    try{return new IntersectionObserver(()=>{},{scrollMargin}).scrollMargin;}
    catch(e){return e.name;}
  };
  checks.push(['기본',...[undefined,'','0%','0px 0%','-0.1px','1px 2px 3%','+2.9Px 3% -1.2px 4px'].map(parse)]);
  checks.push(['오류',...['1em','0','1px 2px 3px 4px 5px','1px 2',Symbol()].map(parse)]);
  const log=[];
  const live=new IntersectionObserver(entries=>log.push(...entries.map(e=>e.intersectionRatio)),
    {root:inner,scrollMargin:'8px',threshold:[0,0.5,0.75,1]});
  live.observe(child);
  try {
    for(const [step,next] of [['처음',false],['이동',true],['복원',false]]) {
      if(step!=='처음')change(next);
      for(let n=0;;n++){
        if(n===100)throw Error('제출 대기');
        await new Promise(done=>setTimeout(done,24));
        try{if(outer.getBoundingClientRect().x===(next?32:0))break;}
        catch(e){if(e.name!=='InvalidStateError')throw e;}
      }
      const groups=[
        ['안쪽',inner,'8px'],['안쪽 축소',inner,'-8px'],['함께',inner,'8px','4px'],
        ['비율',inner,'25%'],['비율 함께',inner,'25%','25%'],
        ['바깥',outer,'16px'],['바깥 축소',outer,'-8px'],['양쪽',outer,'8px 4px -8px 12px','8px'],
        ['조상',outer,'16px','0px',inner],['문서',document,'8px'],['뷰포트',null,'16px'],
        ['기본',null,'0px'],['숨김',inner,'8px','0px',byId('three')],
      ];
      const results=await Promise.all(groups.map(([, ...options])=>read(...options)));
      for(const [i,[key]] of groups.entries())checks.push([step+' '+key,...results[i]]);
    }
    for(let n=0;n<60&&log.length<3;n++)await new Promise(done=>setTimeout(done,20));
    checks.push(['연속',...log]);
  }finally{live.disconnect();}
  return {checks};
}
