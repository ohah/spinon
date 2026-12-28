// 연결된 앱은 읽기만 한다. 별도 트리에서 선택자 입력과 변경 전후 결과를 비교한다.
function compareDom(){
  const checks=[];
  const row=(label,...values)=>checks.push([label,...values]);
  const error=fn=>{try{fn();return '없음';}catch(e){return [e.name,e instanceof DOMException];}};
  const app=document.getElementById('app');
  row('문서',document.querySelector('html')===document.documentElement,
      document.querySelector(':root')===document.documentElement,
      document.querySelector(':scope > body')===document.body,
      document.querySelector('body main#app')===app,
      document.querySelectorAll('#app > div').length,app.closest('html')===document.documentElement);
  const make=(tag,id,cls,parent)=>{
    const node=document.createElement(tag);
    node.id=id;
    node.className=cls;
    if(parent)parent.appendChild(node);
    return node;
  };
  const outer=make('div','outer','shell');
  const box=make('div','box','rows',outer);
  const a=make('p','a','item blue',box);
  const b=make('span','한글','item',a);
  b.setAttribute('data-kind','Start 중간 END');
  box.appendChild(document.createTextNode('띄움'));
  const c=make('p','2:a','item red',box);
  const d=make('span','last','item blue',box);
  const id=v=>v===null?null:v.id;
  const ids=list=>Array.from(list,id);
  const select=q=>ids(box.querySelectorAll(q));
  row('분리',document.querySelector('#outer')===null,outer.matches(':root'),outer.matches(':scope'),
    outer.matches('div#outer.shell'),box.querySelector('#box')===null,box.querySelector(':scope')===null);
  row('범위',select(':scope > .item'),select('div.shell #box .item'),select(':scope .item .item'),
    b.closest(':scope')===b,b.closest('div.shell')===outer,b.closest('.item')===b,b.closest('ul')===null);
  row('이름',select('P'),select('sPaN#한글'),select('#\\32 \\:a'),select('.ITEM'),select('.blue.item'));
  row('순서',select('#last, .blue, p, .item'),select('*'),id(box.querySelector('#last,#a')),select('.missing'));
  row('형제',select('p + p'),select('p ~ span'),select('p > span'),select('p span + p'));
  row('속성',select('[DATA-KIND]'),select('[data-kind^="start" i]'),select('[data-kind~="중간"]'),
    select('[data-kind$="END"]'),select('[data-kind*="t 중"]'),select('[class="item blue"]'));
  row('구조',select(':scope > :first-child'),select(':scope > :last-child'),select('p:nth-child(2)'),
    select('p:nth-of-type(2)'),select(':nth-child(2 of .item)'),select(':only-child'),select(':empty'));
  row('조건',select(':is(.red,span)'),select(':where(span):not(.blue)'),select('.item:not(p, .blue)'));
  row('존재',select('p:has(> span)'),select('p:has(+ .red)'),a.matches(':has(span#한글)'));
  row('가상 요소',select('p::before'),select('p::after,span'),c.matches('::after'));
  row('조상',b.matches('div.shell > .rows > p:first-child span'),c.closest('.shell')===outer,
    c.closest('span')===null,box.closest('#box')===box);
  const list=box.querySelectorAll('.item'),live=box.childNodes;
  row('정적',list instanceof NodeList,list!==box.querySelectorAll('.item'),Object.keys(list),
    list.item(0)===a,list[1]===b,list.item(-1)===null,typeof list[4],ids(list),[...list.keys()]);
  const seen=[];
  list.forEach((el,i,x)=>seen.push([el.id,i,x===list]));
  row('반복',seen,[...list.entries()].map(([i,v])=>[i,id(v)]),ids(list.values()));
  row('오류',...['','[','[x=]','p,','> p','p:unknown-selector','::'].map(q=>error(()=>box.querySelector(q))),
    error(()=>document.querySelectorAll('[')),error(()=>a.matches('[')),error(()=>b.closest('[')));
  row('인수',error(()=>box.querySelector()),error(()=>document.querySelectorAll()),error(()=>c.closest()),
    error(()=>b.matches(Symbol())),error(()=>document.querySelector.call(outer,'div')),
    error(()=>a.querySelectorAll.call(document,'div')),error(()=>b.closest.call(null,'p')));
  const initial=box.querySelectorAll('.missing');
  row('빈 목록',initial.length,initial.item(0)===null,typeof initial[0],initial instanceof NodeList);
  box.insertBefore(d,a);
  a.classList.remove('item');
  box.removeChild(c);
  row('변경',ids(list),select('.item'),live.length,c.matches('p.red'),list[2]===c,c.parentNode===null);
  const arg={toString(){box.appendChild(c);return ':scope > .red';}};
  row('변환',box.querySelector(arg)===c,ids(list),select('.item'));
  box.removeChild(a);
  row('하위 분리',ids(list),select('.item'),b.closest('p')===a,b.closest('.rows')===null,
    list[1].parentNode===list[0],a.querySelector(':scope > span')===b);
  if(typeof globalThis.spinon!=='undefined'){
    for(const q of ['x'.repeat(1025),':not('.repeat(33)+'a'+')'.repeat(33)]){
      if(error(()=>box.querySelector(q))[0]!=='QuotaExceededError')throw Error('선택자 한도');
    }
  }
  const saved=(()=>{
    const parent=make('div','keep',''),child=make('p','kept','',parent);
    const found=parent.querySelectorAll('p');
    parent.removeChild(child);
    return found;
  })();
  return {checks,later(){row('보존',saved.length,ids(saved),saved[0].parentNode===null,ids(list),select('.item'));}};
}
