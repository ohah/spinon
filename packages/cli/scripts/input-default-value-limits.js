// 문서의 UTF-16 상한과 복제 과정에서 공개 접근자를 읽는지 검사한다.
(()=>{
  const check=(ok,label)=>{if(!ok)throw Error(label);};
  function limit(fn) {
    try{fn();}catch(error){if(error.name==='QuotaExceededError')return;throw error;}
    throw Error('문서 한도 거부 누락');
  }
  const x=document.createElement('input');
  x.defaultValue='처음';
  const text='가'.repeat(1048575)+'끝';
  x.value=text;
  x.setSelectionRange(2,4,'backward');
  x.value=text;
  limit(()=>{x.value=text+'!';});
  limit(()=>x.setRangeText('!',0,0));
  limit(()=>x.cloneNode(true));
  check(x.value===text&&x.defaultValue==='처음','값과 초기값');
  check(x.selectionStart===2&&x.selectionEnd===4&&x.selectionDirection==='backward','거부 뒤 선택');
  x.value='다음';
  const bad=()=>{throw Error('복제 중 공개 접근자 호출');};
  Object.defineProperties(x,{value:{get:bad},defaultValue:{get:bad},getAttribute:{value:bad}});
  const y=x.cloneNode(true);
  check(y.value==='다음'&&y.defaultValue==='처음','복제');
  y.defaultValue='수정';
  check(y.value==='다음'&&y.selectionStart===0,'독립 복제본');
})();
