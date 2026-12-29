function compareDom() {
  const checks=[];
  const row=(...args)=>checks.push(args);
  const error=fn=>{try{fn();return '오류 없음';}catch(e){return e.name;}};
  const doc=document,el=name=>doc.createElement(name),txt=t=>doc.createTextNode(t);
  const box=el('div'),start=txt('앞'),end=txt('뒤'),item=el('p'),mark=el('span');
  const text=txt('서울😀');
  item.setAttribute('data-city','서울');
  item.id='one';
  item.style.color='red';
  mark.append(text);
  item.append(mark,txt('시'));
  box.append(start,item,end);
  const children=box.childNodes;
  let calls=0;
  item.addEventListener('선택',()=>calls++);
  item.privateValue=7;
  row('길이',doc.importNode.length,doc.adoptNode.length);
  const shallow=doc.importNode(item);
  row('기본 복사',shallow!==item,shallow.ownerDocument===doc,shallow.childNodes.length,
    shallow.getAttributeNames(),shallow.getAttribute('data-city'),shallow.id,shallow.style.color);
  row('원본 위치',item.parentNode===box,children.length,children[1]===item,shallow.parentNode===null);
  row('기본형',[undefined,null,false,true,0,1,'','false',Symbol(),1n].map(v=>doc.importNode(item,v).childNodes.length));
  row('객체',[{},()=>{},{deep:false},{selfOnly:true},{selfOnly:0},{selfOnly:'false'}].map(v=>doc.importNode(item,v).childNodes.length));
  const seen=[];
  const option=new Proxy({},{get(_,k){seen.push(String(k));return undefined;}});
  const copy=doc.importNode(item,option);
  row('옵션 순서',seen.slice(),copy.childNodes.length);
  row('깊은 복사',copy.isEqualNode(item),copy.firstChild!==mark,copy.firstChild.firstChild!==text,
    copy.getRootNode()===copy,copy.textContent,copy.firstChild.ownerDocument===doc);
  copy.dispatchEvent(new Event('선택'));
  row('별도 상태',calls,copy.privateValue===undefined);
  copy.firstChild.firstChild.data='대전';
  copy.setAttribute('data-city','대전');
  copy.style.color='blue';
  row('독립성',item.getAttribute('data-city'),item.textContent,copy.textContent,item.style.color,copy.style.color);
  const ct=doc.importNode(text,true);
  row('텍스트 복사',ct!==text,ct.data,ct.ownerDocument===doc,ct.parentNode===null,text.parentNode===mark);
  row('문서',error(()=>doc.importNode(doc)),error(()=>doc.adoptNode(doc)));
  for(const name of ['importNode','adoptNode']){
    row(name,error(()=>doc[name]()),error(()=>doc[name](null)),error(()=>doc[name]({})),
      error(()=>doc[name].call(item,item)),error(()=>doc[name].call({},item)));
  }
  row('옵션 예외',error(()=>doc.importNode(item,{customElementRegistry:null})),
    error(()=>doc.importNode(item,{customElementRegistry:{}})),
    error(()=>doc.importNode(item,{get selfOnly(){throw RangeError();}})));
  let read=0;
  row('인수 검사 순서',error(()=>doc.importNode({}, {get selfOnly(){read++;}})),read,
    error(()=>doc.importNode(doc,{get selfOnly(){read++;}})),read);
  const adopted=doc.adoptNode(item);
  row('가져온 객체',adopted===item,adopted.ownerDocument===doc,adopted.parentNode===null,
    adopted.firstChild===mark,adopted.privateValue,adopted.getRootNode()===item);
  row('이전 형제',children.length,children[0]===start,children[1]===end,start.nextSibling===end,end.previousSibling===start);
  adopted.dispatchEvent(new Event('선택'));
  row('기존 리스너',calls,adopted.textContent,doc.adoptNode(adopted)===adopted);
  box.insertBefore(adopted,end);
  row('재삽입',children[1]===adopted,children.length,mark.getRootNode()===box);
  row('텍스트 분리',doc.adoptNode(text)===text,text.parentNode===null,mark.childNodes.length,text.ownerDocument===doc);
  mark.append(text);
  const other=el('span');
  other.append('원본');
  const holder=el('div');
  holder.append(other);
  for(const key of ['cloneNode','parentNode','remove','ownerDocument','childNodes']){
    Object.defineProperty(other,key,{get(){throw Error(key);}});
  }
  holder.removeChild=()=>{throw Error('removeChild');};
  row('덮어쓴 메서드',doc.importNode(other,true).textContent,doc.adoptNode(other)===other,holder.childNodes.length);
  const updated=doc.importNode(mark,{get selfOnly(){mark.append('!');return false;}});
  row('변환 중 갱신',updated.textContent,mark.textContent);
  return {checks,later(){
    adopted.dispatchEvent(new Event('선택'));
    row('다음 작업',calls,box.childNodes[1]===adopted,adopted.firstChild.firstChild===text,copy.textContent);
  }};
}
