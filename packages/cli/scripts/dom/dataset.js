async function compareDom(change){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const error=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  const el=()=>document.createElement('div');
  const d=el();
  const data=d.dataset;
  const keys=()=>Object.keys(data);
  row('객체',data===d.dataset,data!==el().dataset,data instanceof DOMStringMap,
    Object.getPrototypeOf(data)===DOMStringMap.prototype,Object.prototype.toString.call(data));
  row('생성',error(()=>new DOMStringMap()),Reflect.preventExtensions(data),Object.isExtensible(data));
  d.id='분리';
  d.setAttribute('DATA-user-ID','처음');
  d.setAttribute('data-','빈 이름');
  d.setAttribute('data-first--key','연속');
  d.setAttribute('data-abc-2.x_y:z','기호');
  row('이름',keys(),data.userId,data[''],data['first-Key'],data['abc-2.x_y:z']);
  data.userId='수정';
  data.lastID='마지막';
  row('속성 반영',keys(),d.getAttributeNames(),d.getAttribute('data-user-id'),d.getAttribute('data-last-i-d'));
  data.userId='';
  data.count=0;
  data.none=null;
  data.missing=undefined;
  row('문자열',data.userId,data.count,data.none,data.missing,Object.hasOwn(data,'missing'));
  const descriptor=Object.getOwnPropertyDescriptor(data,'userId');
  row('설명자',descriptor.value,descriptor.enumerable,descriptor.configurable,descriptor.writable);
  row('지우기',delete data.userId,delete data.noSuch,d.hasAttribute('data-user-id'),keys());
  data.userId='복원';
  d.removeAttribute('data-');
  row('재삽입',keys(),data.userId,'userId' in data,Object.hasOwn(data,''));
  const copy=d.cloneNode();
  data.userId='변경';
  row('사본',copy.dataset!==data,copy.dataset.userId,copy.dataset===copy.dataset,Object.keys(copy.dataset));
  data.toString='문자열';
  data.constructor='생성자';
  data.__proto__='이름';
  row('상속 이름',data.toString,data.constructor,data.__proto__,Object.hasOwn(data,'__proto__'),
    Object.getPrototypeOf(data)===DOMStringMap.prototype,keys());
  delete data.toString;
  delete data.constructor;
  delete data.__proto__;
  row('상속 복구',data.constructor===DOMStringMap,typeof data.toString,Object.hasOwn(data,'toString'),'toString' in data);
  data[20]='가';
  data[2]='나';
  row('번호 순서',keys(),data[20],data['2']);
  const symbol=Symbol('시험');
  data[symbol]=12;
  row('심벌',data[symbol],Reflect.ownKeys(data).map(String),delete data[symbol],Object.getOwnPropertySymbols(data).length);
  row('정의',Reflect.defineProperty(data,'defined',{value:true}),data.defined,d.getAttribute('data-defined'));
  row('잘못된 키',error(()=>{data['bad-name']='x';}),error(()=>{data['a b']='x';}),delete data['bad-name'],
    Object.hasOwn(data,'bad-name'),data['bad-name']===undefined);
  row('값 변환 오류',error(()=>{data.userId=Symbol();}),
    error(()=>{data['bad-name']={toString(){throw RangeError();}};}),data.userId);
  let count=0;
  data.userId={toString(){count++;data.inner='안쪽';return '바깥';}};
  row('재진입',count,data.userId,data.inner,d.getAttribute('data-user-id'));
  for(const name of ['setAttribute','removeAttribute','getAttribute','getAttributeNames']){
    Object.defineProperty(d,name,{get(){throw Error(name);}});
  }
  data.more='한글';
  row('공개 메서드',data.more,keys().includes('more'),delete data.more,!('more' in data));
  const box=document.getElementById('box');
  const live=box.dataset;
  // 플랫폼 권한은 Chrome의 변경 가능 여부와 나누어 검사한다.
  if(globalThis.spinon?.__internal?.commitDocumentBatch){
    if(error(()=>{live.userId='변조';})!=='InvalidCharacterError'||
      error(()=>{delete live.userId;})!=='InvalidCharacterError'||live.userId!=='start'){
      throw Error('데이터 속성 작성 권한');
    }
  }
  for(const [stage,next] of [['처음',false],['변경',true],['복원',false]]){
    if(stage!=='처음')change(next);
    const value=next?'next':'start';
    for(let n=0;;n++){
      if(n===100)throw Error('장면 대기');
      await new Promise(resolve=>setTimeout(resolve,24));
      try{
        if(live.userId===value&&box.getBoundingClientRect().width===(next?96:128))break;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    row(stage+' 속성',box.dataset===live,live.userId,box.getAttribute('data-user-id'),
      Object.hasOwn(live,'active'),live.active??null);
    row(stage+' 배치',box.getBoundingClientRect().width,getComputedStyle(box).width,
      document.querySelector('[data-user-id="'+value+'"]')===box);
  }
  return {checks};
}
