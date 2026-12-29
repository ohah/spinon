function compareDom(){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const err=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  const ids=list=>Array.from(list,n=>n.id);
  const element=(tag,id,classes)=>{
    const el=document.createElement(tag);
    el.id=id;
    el.className=classes;
    return el;
  };
  const root=element('div','상위','red blue');
  const tags=Element.prototype.getElementsByTagName;
  const classes=Element.prototype.getElementsByClassName;
  const byTag=name=>tags.call(root,name);
  const byClass=name=>classes.call(root,name);
  const all=byTag('*'),spans=byTag('sPaN'),both=byClass('red blue'),live=root.children;
  row('형식',tags.name,classes.name,tags.length,classes.length,document.getElementsByClassName.length,
    document.getElementsByTagName.length,Object.prototype.toString.call(all),both instanceof HTMLCollection);
  row('문서',document.getElementsByTagName('*')[0]===document.documentElement,
    document.getElementsByClassName('spinon-unrelated-5319').length,document.getElementsByTagName('!').length);
  row('보관',byTag('*')===all,byTag('sPaN')===spans,byTag('span')===spans,byClass('red blue')===both,
    byClass('blue red')===both,byTag('red blue')===both,byClass(' red  blue ')===both,
    document.getElementsByTagName('*')===document.getElementsByTagName('*'));
  row('비어 있음',ids(all),ids(both),spans[0]===undefined,all.item(0),live===all);
  const one=element('p','문단','red'),two=element('span','가','blue red red');
  const three=element('span','나','RED blue'),four=element('a','다','red\tblue');
  one.append('문자',two,three);
  root.append(one,'다음',four);
  row('문서 순서',ids(all),ids(live),ids(spans),ids(both),all[1]===two);
  row('태그',ids(byTag('P')),ids(byTag('A')),ids(byTag('div')),ids(byTag('')),ids(byTag(' span')),ids(byTag('#가')));
  row('클래스',ids(byClass('red')),ids(byClass('RED')),ids(byClass('blue red blue')),
    ids(byClass('\nblue\tred\f\r')),ids(byClass('red\u00a0blue')),ids(byClass(' ')),ids(byClass('')));
  row('번호',both.item('1')===four,both.item(4294967296)===two,both.item(-1),both[2]===undefined);
  row('이름',both.namedItem('가')===two,both['다']===four,all.namedItem('상위'),Object.keys(spans));
  two.setAttribute('name','나');
  row('이름 우선순위',spans.namedItem('나')===three,spans['나']===three,spans.namedItem('')===null);
  const saved=root.querySelectorAll('span');
  three.classList.add('red');
  row('토큰 추가',ids(both),ids(saved));
  two.className='red\u00a0blue';
  row('토큰 교체',ids(both),ids(byClass('red\u00a0blue')));
  one.remove();
  row('분리',ids(all),ids(both),ids(spans),ids(saved));
  root.append(one);
  row('복원',ids(all),ids(both),ids(spans),ids(saved));
  four.append(three);
  row('중첩 이동',ids(all),ids(both),ids(spans),ids(saved));
  three.id='item';
  two.id='0';
  row('예약 이름',typeof spans.item,spans.namedItem('item')===three,spans.namedItem('0')===two,spans[0]===three);
  three.className='* 4 [] .x';
  row('텍스트 검색',ids(byClass('*')),ids(byClass(4)),ids(byClass('[] .x')),ids(byClass('x')));
  row('인수 생략',err(()=>tags.call(root)),err(()=>classes.call(root)),
    err(()=>document.getElementsByClassName()),err(()=>document.getElementsByTagName()));
  row('수신자',err(()=>tags.call(document,'p')),err(()=>classes.call({},'p')),
    err(()=>Document.prototype.getElementsByTagName.call(root,'p')),err(()=>classes.call(document.createTextNode(''),'x')));
  row('문자열',err(()=>byTag(Symbol())),err(()=>byClass(Symbol())),ids(byClass(null)),ids(byTag(undefined)));
  let calls=0;
  const convert={toString(){calls++;two.id='새';two.className='red blue';return 'red blue';}};
  row('변환',ids(byClass(convert)),calls,ids(both));
  row('변환 오류',err(()=>byTag({toString(){throw new RangeError();}})),err(()=>tags.call(null,convert)),calls);
  const tricky=element('span','빈','red blue');
  root.prepend(tricky);
  for(const key of ['getAttribute','childNodes','querySelectorAll','classList','localName']){
    Object.defineProperty(tricky,key,{get(){throw Error(key);}});
  }
  row('사용자 속성',ids(all),ids(spans),ids(both),ids(live));
  const entries=[];
  for(const n of spans){
    entries.push(n.id);
    if(n===tricky)tricky.remove();
  }
  row('반복 중 변경',entries,ids(spans),ids(both));
  two.removeAttribute('class');
  row('속성 제거',ids(both),ids(byClass('blue')));
  return {checks,later(){
    row('다음 작업',byTag('*')===all,byClass('red blue')===both,ids(spans),ids(saved),ids(both),ids(all));
  }};
}
