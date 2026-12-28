// 모바일 한도는 표준의 비교 행과 구분해서 검사한다.
function compareDom(){
  const checks=[];
  // 경계를 반복해도 잘못된 요청이 후속 정상 생성의 예약 슬롯을 차지하면 안 된다.
  if(typeof globalThis.spinon!=='undefined'){
    const name='a'.repeat(1025);
    for(let i=0;i<257;i++){
      let failure;
      try{document.createElement(name);}catch(e){failure=e.name;}
      if(failure!=='InvalidCharacterError')throw Error('이름 '+i+' '+failure);
    }
  }
  const row=(name,...values)=>checks.push([name,...values]);
  const error=fn=>{try{fn();return '없음';}catch(e){return e.name;}};
  const box=document.createElement('div'),span=document.createElement('span');
  const first=document.createTextNode('앞'),last=document.createTextNode('끝');
  const inside=document.createTextNode('안');
  const all=box.childNodes,els=box.children;
  const state=()=>[box.textContent,all.length,els.length,box.firstChild?.data??null,box.nodeValue];
  const text=t=>[t.data,t.nodeValue,t.textContent];
  box.appendChild(first);
  box.appendChild(span);
  span.appendChild(inside);
  box.appendChild(last);
  row('혼합',state(),span.textContent);
  box.textContent='한글🌐';
  const next=box.firstChild;
  row('교체',state(),next.nodeType,next.parentNode===box,next.ownerDocument===document,
    box.childNodes===all,box.children===els);
  row('분리',first.parentNode===null,last.parentNode===null,span.parentNode===null,span.firstChild===inside,
    inside.parentNode===span,box.contains(inside),inside.isConnected,first.data,last.data);
  box.textContent=box.textContent;
  row('같은 값',state(),next!==box.firstChild,next.parentNode===null);
  box.textContent='';
  row('빈 값',state(),box.firstChild===null);
  box.textContent=' \n\t ';
  row('공백',state());
  box.textContent=null;
  row('널',state());
  box.textContent=0;
  row('숫자',state());
  box.textContent=undefined;
  row('미정의',state());
  box.textContent='a\u0000b\ud800c';
  row('코드 단위',box.textContent===box.firstChild.data,box.textContent.length,
    Array.from(box.textContent,s=>s.charCodeAt(0)));
  box.textContent=false;
  const saved=box.firstChild;
  saved.textContent='변경';
  row('텍스트',text(saved),state(),saved===box.firstChild);
  saved.textContent=null;
  row('텍스트 널',text(saved),state(),saved===box.firstChild);
  saved.nodeValue='값';
  row('노드 값',text(saved),state());
  saved.nodeValue=null;
  row('노드 널',text(saved),state());
  saved.nodeValue=undefined;
  row('노드 미정의',text(saved),state());
  saved.data=null;
  row('데이터 널',text(saved),state());
  saved.data=undefined;
  row('데이터 미정의',text(saved),state());
  const docRoot=document.documentElement;
  const calls=[];
  const value={toString(){calls.push('호출');return '결과';}};
  box.nodeValue=value;
  document.nodeValue=value;
  document.textContent=value;
  row('무시',calls.slice(),document.textContent,document.nodeValue,document.documentElement===docRoot,state());
  row('기호',error(()=>{document.textContent=Symbol();}),error(()=>{box.nodeValue=Symbol();}),
    error(()=>{saved.nodeValue=Symbol();}),error(()=>{box.textContent=Symbol();}),state(),saved===box.firstChild);
  row('수신자',error(()=>Object.getOwnPropertyDescriptor(Node.prototype,'textContent').set.call({},value)),calls.slice());
  const rejected={toString(){box.appendChild(span);throw new RangeError();}};
  row('변환 실패',error(()=>{box.textContent=rejected;}),state(),box.firstChild===saved,box.lastChild===span);
  box.textContent={toString(){box.appendChild(last);return '다시';}};
  row('재진입',state(),last.parentNode===null,span.parentNode===null,saved.parentNode===null);
  const end=box.firstChild;
  if(typeof globalThis.spinon!=='undefined') {
    const check=(name,ok)=>{if(!ok)throw Error(name);};
    const huge='가'.repeat(1048577);
    for(let i=0;i<257;i++) {
      check('긴 문자 '+i,error(()=>document.createTextNode(huge))==='QuotaExceededError');
      check('긴 대입 '+i,error(()=>{box.textContent=huge;})==='QuotaExceededError');
    }
    check('길이 실패 보존',box.firstChild===end&&all.length===1&&end.data==='다시');
    const many=document.createElement('div');
    const nodes=many.childNodes;
    for(let i=0;i<255;i++)many.appendChild(document.createTextNode(String(i)));
    const left=nodes[0],right=nodes[254];
    check('한도 초과',error(()=>{many.textContent='교체';})==='QuotaExceededError');
    check('자식 보존',nodes.length===255&&nodes[0]===left&&nodes[254]===right);
    many.textContent='';
    check('비우기',nodes.length===0&&left.parentNode===null&&right.parentNode===null);
    for(let i=0;i<254;i++)many.appendChild(document.createTextNode('단위'));
    many.textContent=huge.slice(1);
    check('경계',nodes.length===1&&nodes[0].data===huge.slice(1));
  }
  return {checks,later(){row('다음 작업',state(),end===box.firstChild,span.firstChild===inside);}};
}
