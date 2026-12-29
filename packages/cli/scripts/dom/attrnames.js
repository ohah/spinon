function compareDom(){
  const checks=[];
  const d=document.createElement('div');
  const row=(name,...values)=>checks.push([name,...values]);
  const result=fn=>{try{return fn();}catch(e){return e.name;}};
  row('한글 이름',result(()=>{d.setAttribute('한글','항목');return d.getAttribute('한글');}));
  // 처음 이름부터 거부하는 이전 호스트도 동일한 앱으로 검사한다.
  if(checks[0][1]!=='항목')throw Error('한글 이름 '+checks[0][1]);
  const ascii=Array.from({length:128},(_,index)=>String.fromCharCode(index));
  function probe(k){
    const node=document.createElement('div');
    let converted=0;
    const write=result(()=>{node.setAttribute(k,{toString(){converted++;return '값';}});return 'ok';});
    const read=result(()=>node.getAttribute(k)),has=result(()=>node.hasAttribute(k));
    const remove=result(()=>node.removeAttribute(k)===undefined);
    const toggle=result(()=>node.toggleAttribute(k));
    const data=result(()=>{node.dataset[k]='x';return node.dataset[k];});
    return [write,read,has,remove,toggle,data,converted];
  }
  row('ASCII 문자별 동작',ascii.map(probe));
  row('여러 글자의 금지 문자',Array.from('\0\t\n\f\r /=>',c=>probe('가'+c+'b')));
  row('빈 이름',probe(''));
  row('유니코드', ['é','한글','⌚','💚','a\u0301','\uFFFD','\uFEFF','힣A'].map(probe));
  row('HTML 공백 이외', ['\u000B','\u0085','\u00A0','\u1680','\u2000','\u200a','\u2028','\u2029','\u202f','\u205f','\u3000'].map(probe));
  const names=['1호','-a','@Click','[KEY]','(change)','a:b','x"y','a<b','a\\b','#','💙','a\u000bb','A\u00a0가','ÄBC','äbc'];
  for(const key of names)d.setAttribute(key,key);
  row('보관한 철자',d.getAttributeNames());
  row('입력 철자로 조회',names.map(k=>d.getAttribute(k)));
  row('정확한 이름공간 조회',d.getAttributeNS(null,'@Click'),d.getAttributeNS(null,'@click'),
    d.getAttributeNS('','a\u00a0가'),d.getAttributeNS(null,'a\u000bb'));
  row('등록 순서',d.toggleAttribute('1호',true),d.getAttribute('1호'),d.toggleAttribute('@click'),
    d.toggleAttribute('@click'),d.getAttribute('@Click'),d.getAttributeNames());
  d.removeAttributeNS(null,'a\u000bb');
  d.removeAttributeNS('','a\u00a0가');
  row('공백 문자 제거',d.hasAttribute('a\u000bb'),d.hasAttributeNS(null,'a\u00a0가'));
  d.setAttribute('DaTa-한글-Key','처음');
  const data=d.dataset;
  row('사용자 데이터',data.한글Key,Object.keys(data),Object.hasOwn(data,'한글Key'));
  data.한글Key=2;
  data['@Click']='세 번째';
  data['너비\u00a0Em']=5;
  row('데이터 쓰기',Object.entries(data),d.getAttribute('DATA-한글-KEY'),d.getAttribute('data-@-click'),Object.keys(data));
  row('선택자',d.matches('[한글]'),d.matches('[data-한글-key="2"]'));
  const copy=d.cloneNode(true);
  row('속성과 데이터 복제',copy.isEqualNode(d),copy.getAttributeNames(),copy.dataset.한글Key,copy.dataset['너비\u00a0Em']);
  row('데이터 제거',delete data['너비\u00a0Em'],delete data['@Click'],Object.keys(data),d.isEqualNode(copy));
  row('데이터 키 오류',result(()=>data['-a']=3),result(()=>data['a b']=1),result(()=>data['a/b']=1),
    result(()=>data['a=b']=1),result(()=>data['a>b']=1),Object.keys(data));
  const log=[];
  function arg(key,value){
    return {toString(){log.push(key);return value;}};
  }
  row('잘못된 이름과 변환 순서',result(()=>d.setAttribute(arg('이름','a b'),arg('값','1'))),log.slice());
  row('잘못된 이름과 값 예외',result(()=>d.setAttribute('x/y',{toString(){throw RangeError();}})),
    result(()=>d.setAttribute('a b',Symbol())),result(()=>d.setAttribute(Symbol(),arg('무시','값'))),log.slice());
  row('수신자와 개수',result(()=>d.setAttribute.call({},arg('무시','a'),'x')),result(()=>d.setAttribute(arg('무시','a'))),
    result(()=>d.hasAttribute()),result(()=>d.removeAttribute()),result(()=>d.toggleAttribute()),log.slice());
  row('이름 변환 도중 변경',d.getAttribute({toString(){d.setAttribute('추가','있음');return '추가';}}),
    d.hasAttribute({toString(){d.removeAttribute('추가');return '추가';}}));
  const gone={toString(){d.setAttribute('삭제','있음');return '삭제';}};
  row('이름 변환 도중 삭제',d.removeAttribute(gone)===undefined,d.hasAttribute('삭제'));
  d.setAttribute('값',{toString(){d.setAttribute('값','이전');return '새 값';}});
  row('값 변환 도중 변경',d.getAttribute('값'));
  row('토글 중 변경',d.toggleAttribute({toString(){d.setAttribute('토글','이전');return '토글';}}),d.hasAttribute('토글'));
  const mark=()=>{d.setAttribute('변환','남음');throw SyntaxError();};
  row('변환 예외',result(()=>d.setAttribute('한글',{toString:mark})),d.getAttribute('변환'),d.getAttribute('한글'));
  const unreadable=['\ud800','\udfff','a'.repeat(1025),'a b','a\0b','a=b','a>b','a/b',''];
  row('없는 이름',unreadable.map(k=>[d.getAttribute(k),d.hasAttribute(k),d.removeAttribute(k)===undefined]));
  const limit='💙'.repeat(512);
  d.setAttribute(limit,'경계');
  row('이름 길이',d.getAttribute(limit),d.toggleAttribute(limit),d.hasAttribute(limit));
  const other=document.createElement('div');
  other.setAttribute(null,null);
  other.setAttribute(undefined,undefined);
  row('문자열 변환',other.getAttribute(null),other.getAttribute(undefined),other.getAttributeNames());
  row('반전 예외',result(()=>d.toggleAttribute('bad name',false)),result(()=>d.toggleAttribute('a=b',true)));
  row('기호 예외',result(()=>d.removeAttribute(Symbol())),result(()=>d.hasAttribute(Symbol())),result(()=>d.getAttribute(Symbol())));
  const guarded=document.createElement('div');
  for(const key of ['getAttribute','setAttribute','removeAttribute','hasAttribute']){
    Object.defineProperty(guarded,key,{get(){throw RangeError();}});
  }
  guarded.dataset.새값='테스트';
  row('공개 메서드 가림',guarded.toggleAttribute('◆'),guarded.dataset.새값,guarded.getAttributeNames());
  if(globalThis.spinon?.__internal?.commitDocumentBatch){
    const button=document.querySelector('button');
    if(!button||button.removeAttribute('아직-없음')!==undefined||button.hasAttribute('한글')||
        result(()=>button.setAttribute('한글','변경'))!=='InvalidCharacterError'||button.hasAttribute('한글')){
      throw Error('소유권');
    }
    for(const key of ['\ud800','\udfff',limit+'a']){
      if(result(()=>d.setAttribute(key,'x'))!=='InvalidCharacterError'||d.hasAttribute(key))throw Error('호스트 이름 제한');
    }
  }
  return {checks,later(){
    row('다음 작업',d.getAttribute('한글'),copy.dataset.한글Key,Object.keys(data),d.hasAttribute('토글'));
  }};
}
