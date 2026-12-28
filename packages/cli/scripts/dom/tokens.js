// 토큰 배열과 속성 원문은 일부러 따로 비교한다.
function compareDom(){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const error=fn=>{try{fn();return '없음';}catch(e){return [e.name,e instanceof DOMException];}};
  const el=document.createElement('div'),list=el.classList;
  const raw=()=>el.getAttribute('class');
  const state=()=>[raw(),el.className,list.value,String(list),list.length,[...list]];
  row('초기',state(),el.classList===list,list instanceof DOMTokenList,Object.prototype.toString.call(list),
      error(()=>new DOMTokenList()),typeof document.classList,typeof document.createTextNode('').classList);
  row('없는 속성',list.remove('x')===undefined,raw(),list.toggle('x',false),raw(),list.replace('x','y'),raw());
  row('빈 추가',list.add()===undefined,state());
  el.setAttribute('class',' a\tA\n한\r한\f두  a  \u00a0\u000b ');
  row('공백',state(),list.contains('A'),list.contains('a'),list.contains(''),list.contains('한 두'),
      list.contains('\u00a0\u000b'),list.contains('한'));
  row('조회',list[0],list.item(1),list.item(1.9),list.item(4294967296),list.item(-1),typeof list[30],
      Object.keys(list),0 in list,5 in list,Object.hasOwn(list,2));
  row('순번 보호',Reflect.set(list,'0','새'),Reflect.deleteProperty(list,0),state());
  const seen=[],receiver={};
  list.forEach(function(v,i,l){seen.push([v,i,this===receiver,l===list]);},receiver);
  row('순회',[...list.keys()],[...list.values()],[...list.entries()],seen);
  row('추가',list.add('a','가','나','가')===undefined,state());
  row('제거',list.remove('a','a','없음','가')===undefined,state());
  el.className='  가 나   가  ';
  row('유지',list.toggle('가',true),raw(),list.toggle('다',false),raw(),list.replace('다','가'),state());
  row('토글',list.toggle('가'),raw(),list.toggle('다'),raw(),list.toggle('다',undefined),raw(),
      list.toggle('다',undefined),raw(),list.toggle('나',0),list.toggle('라','false'),state());
  list.value=' a  b c a   ';
  row('앞 교체',state(),list.replace('a','c'),state());
  el.classList='  a b c a  ';
  row('뒤 교체',state(),list.replace('c','a'),state(),list===el.classList);
  el.className=' a    b ';
  row('동일 교체',list.replace('a','a'),raw(),list.replace('a','새'),state());
  list.value='   a a b  ';
  row('빈 변경',list.remove()===undefined,raw(),list.add()===undefined,state());
  el.removeAttribute('CLASS');
  row('속성 제거',state(),list.remove()===undefined,raw());
  list.value=null;
  row('값 변환',state(),list.add(1,null,false,undefined)===undefined,state());
  list.value=' x x  y  ';
  row('인수',error(()=>list.replace('x')),error(()=>list.toggle()),error(()=>list.contains()),
      error(()=>list.item()),error(()=>list.supports()),error(()=>list.supports('x')),state());
  row('빈 토큰',error(()=>list.add('z','')),error(()=>list.remove('x','')),error(()=>list.toggle('')),
      error(()=>list.replace('x','')),error(()=>list.replace(' ','',1)),state());
  row('공백 오류',error(()=>list.add('z',' x')),error(()=>list.remove('x','\t')),error(()=>list.toggle('x\n')),
      error(()=>list.replace('x','z\r')),error(()=>list.replace('\f','x')),state());
  row('기호',error(()=>list.add('',Symbol())),error(()=>list.remove('x',Symbol())),
      error(()=>list.replace(' ',Symbol())),error(()=>{list.value=Symbol();}),error(()=>list.item(1n)),state());
  row('수신자',error(()=>list.add.call(el,'a')),error(()=>list.contains.call([],1)),error(()=>list.toString.call({})),
      error(()=>Object.getOwnPropertyDescriptor(Element.prototype,'classList').get.call(document)),state());
  const calls=[];
  const change={toString(){el.className='m n';calls.push(raw());return 'o';}};
  const reject={toString(){calls.push(raw());throw new RangeError();}};
  row('재진입',list.add(change,'p')===undefined,state(),error(()=>list.remove('n',reject)),state(),calls);
  const it=list.values();
  const first=it.next().value;
  list.remove('m');
  row('반복 중 제거',first,[...it],state());
  const visited=[];
  list.forEach((v,i)=>{visited.push(v);if(i===0)list.add('q');});
  row('순회 중 추가',visited,state());
  list.value='__proto__ constructor toString item 0';
  row('이름',state(),list.contains('__proto__'),typeof list.item,typeof list.toString);
  const saved=(()=>{const parent=document.createElement('p');parent.className='다음 작업';return parent.classList;})();
  return {checks,later(){row('다음 작업',saved.value,saved.toggle('다음'),[...saved],state());}};
}
