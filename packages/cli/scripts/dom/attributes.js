function compareDom(){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const error=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  const make=()=>document.createElement('div');
  const d=make();
  const list=()=>d.getAttributeNames();
  row('빈 요소',list(),d.hasAttributes(),list()===list());
  row('인수 개수',d.toggleAttribute.length,d.getAttributeNames.length,d.hasAttributes.length);
  d.setAttribute('TITLE','처음');
  d.className='검사';
  d.id='순서';
  const detached=list();
  row('입력 순서',d.hasAttributes(),list(),Array.isArray(detached));
  detached.splice(0,2);
  row('배열 독립',list(),detached);
  d.setAttribute('title','나중');
  row('같은 이름',list(),d.getAttribute('TITLE'));
  const same=make();
  same.id=d.id;
  same.className=d.className;
  same.setAttribute('title','나중');
  row('순서와 동등성',same.getAttributeNames(),d.isEqualNode(same));
  const copy=d.cloneNode();
  row('복제 순서',copy.getAttributeNames(),copy.isEqualNode(d));
  d.removeAttribute('CLASS');
  d.setAttribute('class','검사');
  row('재삽입',list(),copy.getAttributeNames(),copy.isEqualNode(d));
  row('제거',d.toggleAttribute('tITLe'),d.hasAttribute('title'),list());
  row('생성',d.toggleAttribute('TITLE'),d.getAttribute('title'),list());
  d.setAttribute('title','유지');
  row('그대로',d.toggleAttribute('title',true),d.getAttribute('title'),list());
  row('거짓',d.toggleAttribute('title',false),d.toggleAttribute('title',0),list());
  row('불리언',d.toggleAttribute('title','false'),d.toggleAttribute('title',{valueOf(){throw Error();}}),list());
  row('명시한 생략값',d.toggleAttribute('title',undefined),d.toggleAttribute('title',undefined),list());
  row('비어 있는 값',d.toggleAttribute('title',null),d.toggleAttribute('title',''),list());
  let conversions=0;
  const key={toString(){conversions++;d.setAttribute('title','바꿈');return 'TITLE';}};
  row('이름을 바꾸는 중',d.toggleAttribute(key),conversions,list());
  row('인수 오류',error(()=>d.toggleAttribute()),error(()=>d.toggleAttribute(Symbol())),error(()=>d.toggleAttribute('bad name',false)));
  row('변환 오류',error(()=>d.toggleAttribute({toString(){throw RangeError();}})),list());
  row('수신자 오류',error(()=>d.getAttributeNames.call(document)),error(()=>d.hasAttributes.call({})),
    error(()=>d.toggleAttribute.call(document.createTextNode('가'),'name')));
  for(const name of list())d.removeAttribute(name);
  row('마지막 삭제',d.hasAttributes(),list());
  for(const key of ['data-hint','a:b','a.b','a_c','__proto__','constructor'])d.toggleAttribute(key);
  row('이름 구분',list(),d.getAttribute('__proto__'),d.hasAttributes());
  const root=make();
  root.appendChild(d);
  const child=root.cloneNode(true).firstChild;
  row('자손 복제',child.getAttributeNames(),child.isEqualNode(d));
  const large=make();
  for(let i=0;i<256;i++)large.setAttribute('data-n'+i,String(i));
  const names=large.getAttributeNames();
  row('대량 조회',large.hasAttributes(),names.length,names.every((v,i)=>v==='data-n'+i));
  // 모바일에서는 프레임워크가 소유한 버튼과 복제 한도를 별도로 검사한다.
  if(globalThis.spinon?.__internal?.commitDocumentBatch){
    const button=document.querySelector('button');
    if(!button||button.toggleAttribute('data-trial',false)||
      error(()=>button.toggleAttribute('data-trial'))!=='InvalidCharacterError'||button.hasAttribute('data-trial')){
      throw Error('버튼 속성 작성 권한');
    }
    if(error(()=>large.cloneNode())!=='QuotaExceededError'||large.getAttributeNames().length!==256){
      throw Error('조회와 복제 한도');
    }
  }
  const tricky=make();
  Object.defineProperties(tricky,{
    getAttribute:{get(){throw Error('읽기');}},
    setAttribute:{get(){throw Error('쓰기');}},
    removeAttribute:{get(){throw Error('삭제');}},
    getAttributeNames:{get(){throw Error('목록');}},
  });
  row('사용자 프로퍼티',tricky.toggleAttribute('open'),tricky.hasAttributes(),
    Element.prototype.getAttributeNames.call(tricky),tricky.toggleAttribute('open'));
  return {checks,later(){
    row('다음 작업',list(),copy.getAttributeNames(),child.isEqualNode(d),large.getAttribute('data-n255'),tricky.hasAttributes());
  }};
}
