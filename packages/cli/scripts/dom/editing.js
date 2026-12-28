function compareDom(){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const err=fn=>{try{fn();return '성공';}catch(e){return [e.name,e.code??null];}};
  const box=()=>document.createElement('div'),text=t=>document.createTextNode(t);
  const units=t=>Array.from({length:t.length},(_,i)=>t.data.charCodeAt(i));
  const add=(p,...items)=>items.forEach(n=>p.appendChild(n));
  const shape=p=>Array.from(p.childNodes,n=>n.nodeType===3?n.data:n.localName);
  const parent=box(),a=text('A'),b=text('B'),c=text('C'),d=text('D');
  const all=parent.childNodes;
  add(parent,a,b,c,d);
  row('자기',parent.replaceChild(b,b)===b,shape(parent),b.parentNode===parent);
  row('바로 다음',parent.replaceChild(c,b)===b,shape(parent),all[1]===c,b.parentNode===null);
  row('바로 앞',parent.replaceChild(c,d)===d,shape(parent),all===parent.childNodes);
  add(parent,b,d);
  row('먼 뒤',parent.replaceChild(d,a)===a,shape(parent),d.nextSibling===c);
  row('먼 앞',parent.replaceChild(d,b)===b,shape(parent),c.nextSibling===d);
  const inner=box(),leaf=text('안'),other=box();
  add(inner,leaf);
  add(other,inner);
  row('부모 이동',parent.replaceChild(inner,c)===c,shape(parent),other.childNodes.length,
    inner.parentNode===parent,c.parentNode===null);
  row('자손 승격',parent.replaceChild(leaf,inner)===inner,shape(parent),
    inner.firstChild===null,inner.parentNode===null,leaf.parentNode===parent);
  row('타입',err(()=>parent.replaceChild(a)),err(()=>parent.replaceChild(null,leaf)),
    err(()=>parent.replaceChild(a,{})),err(()=>Node.prototype.replaceChild.call({},a,b)));
  row('계층',err(()=>parent.replaceChild(parent,leaf)),err(()=>parent.replaceChild(document,leaf)),
    err(()=>leaf.replaceChild(a,b)),err(()=>parent.replaceChild(a,other)));
  add(other,parent);
  row('오류 우선순위',err(()=>parent.replaceChild(other,b)),err(()=>parent.replaceChild(document,b)),
    err(()=>parent.replaceChild(other,leaf)),shape(parent),other.firstChild===parent);
  const p=box(),left=text('앞🌐뒤'),tail=text('끝'),barrier=box(),right=text('밖');
  add(p,left,tail,barrier,right);
  const nodes=p.childNodes;
  row('인접 문자열',left.length,left.wholeText,tail.wholeText,right.wholeText);
  const half=left.splitText(2);
  row('UTF-16 경계',units(left),units(half),half.wholeText,nodes[1]===half,
    half.nextSibling===tail,half.previousSibling===left,half.ownerDocument===document);
  const atEnd=tail.splitText(tail.length),start=left.splitText(0);
  row('양 끝',left.length,units(start),atEnd.data,atEnd.nextSibling===barrier,tail.wholeText);
  const empty=text(''),white=text('  '),last=text('속'),after=text('');
  add(barrier,empty,white,last,after);
  row('병합',p.normalize()===undefined,shape(p),shape(barrier),nodes[0]===start,
    barrier.firstChild===white,right.previousSibling===barrier,white.wholeText);
  row('병합 뒤 분리',[left,half,tail,atEnd,empty,last,after].map(n=>n.parentNode===null),
    units(half),tail.data,last.wholeText,empty.data);
  row('재실행',p.normalize()===undefined,p.firstChild===start,nodes===p.childNodes,shape(p));
  const detached=text('하나둘');
  const split=detached.splitText(1.9);
  row('분리 분할',detached.wholeText,split.wholeText,split.parentNode===null,split.normalize()===undefined);
  row('범위',err(()=>split.splitText(-1)),err(()=>split.splitText(3)),err(()=>split.splitText()),
    err(()=>split.splitText(0n)),err(()=>split.splitText(Symbol())),split.data);
  row('정수 변환',[undefined,null,NaN,Infinity,-0.2,2**32+1,'1'].map(v=>text('ab').splitText(v).data));
  const move=text('a');
  const carried=move.splitText({valueOf(){move.data='abc';add(p,move);return 2;}});
  row('변환 중 이동',move.data,carried.data,carried.parentNode===p,p.lastChild===carried);
  row('변환 예외',err(()=>move.splitText({valueOf(){throw new RangeError();}})),shape(p));
  row('수신자',err(()=>Text.prototype.splitText.call(p,0)),err(()=>Node.prototype.normalize.call({})));
  const blank=box();
  add(blank,text(''),text(''));
  blank.normalize();
  row('전부 비어있음',blank.childNodes.length,blank.firstChild);
  const data=text('ab🌐ef');
  row('상속',data instanceof CharacterData,CharacterData.prototype instanceof Node,
    Object.getPrototypeOf(Text.prototype)===CharacterData.prototype,err(()=>new CharacterData()));
  row('부분 읽기',data.substringData(2,2),data.substringData(4,-1),data.substringData(6,100),
    data.substringData(1,0),data.substringData(2**32+1,1.8));
  row('선택 교체',data.replaceData(2,2,'한')===undefined,data.data,data.length);
  row('삽입',data.insertData(2,'글')===undefined,data.data,data.length);
  row('추가',data.appendData(null)===undefined,data.data,data.length);
  row('삭제',data.deleteData(4,-1)===undefined,data.data,data.length);
  row('끝에 쓰기',data.replaceData(data.length,99,undefined)===undefined,data.data);
  row('범위 오류',err(()=>data.deleteData(-1,0)),err(()=>data.substringData(30,0)),
    err(()=>data.insertData(80,'무시')),err(()=>data.replaceData(42,0,'무시')),data.data);
  row('인수 오류',err(()=>data.substringData(1)),err(()=>data.replaceData(1,1)),
    err(()=>data.insertData(0)),err(()=>data.deleteData(0)),err(()=>data.appendData()),
    err(()=>data.replaceData(0,1n,'x')),err(()=>data.appendData(Symbol())));
  const calls=[];
  const from={valueOf(){calls.push('offset');return 1;}};
  const length={valueOf(){calls.push('count');return 2;}};
  const string={toString(){calls.push('data');data.data='1234';return 'a';}};
  data.replaceData(from,length,string);
  row('순서',calls.join(','),data.data);
  const wrong={toString(){data.data='예외';throw new RangeError();}};
  row('순서 예외',err(()=>data.insertData(100,wrong)),data.data,
    err(()=>CharacterData.prototype.appendData.call(parent,string)),calls.length);
  data.data=null;
  row('널 대입',data.length,data.data,err(()=>CharacterData.prototype.deleteData.call({},from,length)),calls.length);
  data.data='🌐';
  data.deleteData(0,1);
  row('단위 삭제',units(data));
  data.insertData(0,'\ud83c');
  row('단위 복구',data.data,data.wholeText);
  return {checks,later(){
    row('다음 작업',all===parent.childNodes,shape(parent),nodes===p.childNodes,shape(p),
      start.wholeText,half.parentNode===null,carried.previousSibling===move);
  }};
}
