async function compareDom(change) {
  const checks=[];
  const row=(...a)=>checks.push(a);
  const make=options=>new IntersectionObserver(()=>{},options);
  function outcome(fn){try{return fn();}catch(e){return e.name;}}
  const thresholds=threshold=>outcome(()=>make({threshold}).thresholds.map(String));
  const defaults=make();
  row('기본값',defaults.delay,defaults.trackVisibility,defaults.thresholds.map(String));
  row('목록',Object.isFrozen(defaults.thresholds),defaults.thresholds===defaults.thresholds);
  for(const [name,value] of [
    ['소수',0.1],['정렬',[0.2,0.1,0.1]],['반올림',[-1e-50,1.000000001]],
    ['범위',1.00001],['큰 수',1e40],['무한대',Infinity],['비수',NaN],
    ['빈 배열',[]],['빈 값',null],['문자열','0.2'],['집합',new Set([0.3])],
    ['유사 숫자',{valueOf(){return 0.25;}}],['잘못된 반복자',{[Symbol.iterator]:23,valueOf(){return 0.5;}}],
    ['기호',Symbol()],['정수',1n],
  ])row(name,thresholds(value));
  row('음의 0',Object.is(make({threshold:-0}).thresholds[0],-0));
  const access=[];
  const options=new Proxy({},{get(_,k){access.push(String(k));return undefined;}});
  row('콜백 검사',outcome(()=>new IntersectionObserver(1,options)),access.slice());
  make(options);
  row('옵션 순서',access.slice());
  row('사전',[null,0,'',true].map(o=>outcome(()=>make(o).delay)));
  row('지연',[0,0.9,'0',NaN,Infinity].map(delay=>outcome(()=>make({delay}).delay)));
  row('오류 순서',outcome(()=>make({rootMargin:'bad',threshold:NaN})),
    outcome(()=>make({rootMargin:'bad',threshold:-1})));
  let calls=0;
  const list=thresholds({get [Symbol.iterator](){
    calls++;
    return function*(){yield 0.1;yield 0.6;};
  }});
  row('한 번 읽기',calls,list);
  const byId=id=>document.getElementById(id);
  const box=byId('box'),root=byId('inner'),targets=[byId('one'),byId('two')];
  const logs=[[],[]];
  const live=targets.map((target,i)=>{
    const observer=new IntersectionObserver(entries=>{
      for(const entry of entries)logs[i].push(String(entry.intersectionRatio));
    },{root,threshold:[0.1000000018]});
    observer.observe(target);
    return observer;
  });
  try {
    for(const [name,next] of [['처음',false],['경계',true],['복원',false]]){
      if(name!=='처음')change(next);
      for(let n=0;;n++){
        if(n===100)throw Error('제출 대기');
        await new Promise(done=>setTimeout(done,24));
        if(box.className!==(next?'next':'start'))continue;
        try{
          if(targets[0].getBoundingClientRect().left-root.getBoundingClientRect().left===(next?-144:-136))break;
        }catch(e){if(e.name!=='InvalidStateError')throw e;}
      }
      const current=await new Promise((resolve,reject)=>{
        const observer=new IntersectionObserver(entries=>{
          clearTimeout(timer);
          observer.disconnect();
          resolve(entries.map(e=>[e.target.id,e.intersectionRect.width,String(e.intersectionRatio)]));
        },{root});
        const timer=setTimeout(()=>{observer.disconnect();reject(Error('교차 알림 대기'));},2500);
        for(const target of targets)observer.observe(target);
      });
      row(name,current);
      row(name+' 누적',logs[0].slice(),logs[1].slice());
    }
  } finally {for(const observer of live)observer.disconnect();}
  return {checks};
}
