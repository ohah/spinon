// 공개 프로퍼티를 가려도 내부 종류에 따라 동작하며 원문과 현재 값을 별도로 지킨다.
(()=>{
  function check(ok,label){if(!ok)throw Error(label);}
  const x=document.createElement('input');
  const big='b'.repeat(1048576);
  x.value=big;
  x.type='hidden';
  check(x.value===big&&x.defaultValue===big&&x.selectionStart===null,'최대 길이');
  x.type='text';
  x.defaultValue='before';
  x.value='later';
  x.type='FiLe';
  const bad=()=>{throw Error('공개 접근자를 호출했습니다');};
  Object.defineProperties(x,{type:{get:bad},getAttribute:{value:bad}});
  let error;
  try{x.value='ignored';}catch(e){error=e.name;}
  check(error==='InvalidStateError'&&x.value===''&&x.defaultValue==='before','파일 선택 없음');
  x.value=null;
  const copy=x.cloneNode(true);
  check(copy.type==='file'&&!copy.value&&copy.defaultValue==='before','복제');
  copy.type='text';
  check(copy.value==='before','문자 입력으로 복귀');
  const y=document.createElement('input');
  y.multiple=true;
  y.type='email';
  y.value='  a@b , c@d ';
  y.setAttribute('type','radio');
  check(y.matches('[value="a@b,c@d"]')&&y.value==='a@b,c@d','속성 선택자');
  y.removeAttribute('value');
  check(!y.matches('[value]')&&y.value==='on','기본 on');
})();
