function compareDom(){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const error=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  function create(id){
    const item=document.createElement('div');
    item.id=id;
    return item;
  }
  const items=n=>Array.from(n.childNodes,v=>v.nodeType===1?v.id:'#'+v.data);
  const parent=create('부모'),target=create('기준'),before=create('앞'),after=create('뒤');
  parent.append(before,target,after);
  const insert=Element.prototype.insertAdjacentElement;
  const text=Element.prototype.insertAdjacentText;
  row('형식',insert.name,insert.length,text.name,text.length,
    ...[insert,text].map(f=>Object.values(Object.getOwnPropertyDescriptor(Element.prototype,f.name)).slice(1)));
  const positions=['BeforeBegin','AFTERBEGIN','beforeend','afterEnd'];
  const nodes=positions.map((_,i)=>create('항목'+i));
  for(const [i,pos] of positions.entries()){
    const node=nodes[i];
    row('요소 '+i,insert.call(target,pos,node)===node,items(parent),items(target));
    row('문자 '+i,text.call(target,pos,'값'+i)===undefined,items(parent),items(target));
  }
  row('이동',insert.call(target,'beforeend',nodes[0])===nodes[0],items(parent),items(target));
  row('맨 앞',insert.call(target,'afterbegin',nodes[0])===nodes[0],items(target));
  row('같은 자리',insert.call(target,'afterbegin',nodes[0])===nodes[0],items(target));
  row('자신 앞',target.insertAdjacentElement('beforebegin',target)===target,items(parent));
  row('자신 뒤',target.insertAdjacentElement('afterend',target)===target,items(parent));
  row('순환',error(()=>insert.call(target,'afterbegin',target)),
    error(()=>insert.call(target,'beforeend',parent)),error(()=>insert.call(target,'afterend',parent)),items(parent));
  const detached=create('분리');
  row('바깥 요소',detached.insertAdjacentElement('beforebegin',before)===null,
    detached.insertAdjacentElement('afterend',after)===null,items(parent));
  row('바깥 문자',detached.insertAdjacentText('beforebegin',1)===undefined,
    detached.insertAdjacentText('afterend',2)===undefined,items(detached));
  detached.insertAdjacentText('beforeend','');
  detached.insertAdjacentText('beforeend','<p>글</p>');
  detached.insertAdjacentText('beforeend',null);
  detached.insertAdjacentText('afterbegin',undefined);
  row('합치지 않는 문자',items(detached),detached.textContent);
  row('위치 문법',...[' beforebegin','afterend ','before-end','','afterbegİn','afterbegin\0'].map(
    pos=>error(()=>detached.insertAdjacentText(pos,'실패'))));
  row('인수 개수',error(()=>target.insertAdjacentElement()),error(()=>target.insertAdjacentElement('afterbegin')),
    error(()=>target.insertAdjacentText()),error(()=>target.insertAdjacentText('beforeend')));
  row('요소 검사',...[null,undefined,document,document.createTextNode('x'),{},'문자'].map(
    arg=>error(()=>insert.call(target,'bad',arg))));
  row('문자 검사',error(()=>text.call(target,Symbol(),1)),error(()=>text.call(target,'bad',Symbol())),
    error(()=>insert.call(target,'bad',before)),error(()=>text.call(target,'bad','끝')));
  row('수신자',...[{},document,document.createTextNode('y')].map(
    arg=>[error(()=>insert.call(arg,'beforeend',before)),error(()=>text.call(arg,'beforeend','내용'))]));
  const log=[];
  const pos={toString(){log.push('위치');return 'unknown';}};
  const value={toString(){log.push('내용');throw new RangeError();}};
  row('변환',error(()=>text.call(target,pos,value)),log.join(','));
  log.length=0;
  row('인수 순서',error(()=>insert.call(target,pos,{})),log.join(','));
  log.length=0;
  row('수신자 순서',error(()=>text.call({},pos,value)),log.join(','));
  const group=create('묶음'),other=create('다른');
  group.append(other);
  text.call(other,'afterend',{toString(){other.remove();return '제외';}});
  row('변환 중 분리',items(group),items(other));
  const moving={toString(){group.append(other);return 'beforebegin';}};
  row('변환 중 이동',insert.call(other,moving,before)===before,items(group),items(parent));
  const tricky=create('속성');
  group.append(tricky);
  for(const key of ['append','before','after','prepend','parentNode','nextSibling','insertBefore','appendChild']){
    Object.defineProperty(tricky,key,{get(){throw Error(key);}});
  }
  text.call(tricky,'beforebegin','앞');
  text.call(tricky,'afterend','뒤');
  insert.call(tricky,'beforeend',after);
  row('사용자 속성',items(group),items(tricky),items(parent));
  row('노드 문자열',text.call(target,'beforeend',document.createTextNode('글자'))===undefined,target.lastChild.data);
  return {checks,later(){
    row('다음 작업',items(parent),items(target),items(group),items(detached),after.parentNode===tricky);
  }};
}
