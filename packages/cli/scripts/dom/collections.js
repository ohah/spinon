// Chrome과 모바일에는 같은 함수를 전달한다. 문자열이나 숫자로 만든 결과만 비교한다.
function compareDom(){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const error=fn=>{try{fn();return '없음';}catch(e){return e.name;}};
  const root=document.getElementById('app');
  row('앱',root===document.body.firstChild,root.parentNode===document.body,root.isConnected,
      root.children.length,root.firstElementChild===root.firstChild,document.getElementById('')===null);
  const box=document.createElement('div');
  const a=document.createElement('span'),b=document.createElement('p'),c=document.createElement('a');
  const l=document.createTextNode('왼쪽'),r=document.createTextNode('오른쪽');
  const all=box.childNodes,els=box.children;
  const name=node=>node===null?'null':node===undefined?'undefined':node.nodeType===3?node.data:node.localName;
  const names=list=>Array.from(list,name);
  row('빈 목록',all.length,els.length,all===box.childNodes,els===box.children,
    name(all.item(0)),name(els[0]),box.childElementCount,name(box.lastChild),name(box.firstElementChild));
  row('빈 텍스트',l.childNodes.length,name(l.lastChild),typeof l.children,typeof l.childElementCount);
  row('인터페이스',all instanceof NodeList,els instanceof HTMLCollection,
      Object.prototype.toString.call(all),Object.prototype.toString.call(els),
      error(()=>new NodeList()),error(()=>new HTMLCollection()),typeof els.forEach);
  for(const child of [l,a,r,b]) box.appendChild(child);
  row('혼합',names(all),names(els),all.length,els.length,box.childElementCount,all===box.childNodes,els===box.children);
  row('관계',box.lastChild===b,box.firstElementChild===a,box.lastElementChild===b,
      l.previousSibling===null,a.previousSibling===l,b.previousSibling===r,
      b.previousElementSibling===a,a.nextElementSibling===b,r.previousElementSibling===a,
      r.nextElementSibling===b,l.nextElementSibling===a,b.nextElementSibling===null,typeof document.nextElementSibling);
  row('조회',all[1]===a,all.item(2)===r,els[1]===b,els.item(0)===a,name(all[4]),name(all.item(4)),
      name(els[-1]),name(els.item(-1)),name(els['01']),name(all['-0']),name(els.item(1.9)),name(all.item(4294967296)));
  row('인수',error(()=>all.item()),error(()=>els.item()),error(()=>els.namedItem()),
      error(()=>all.item(1n)),error(()=>els.item(Symbol())),error(()=>els.namedItem(Symbol())),
      error(()=>document.getElementById()),error(()=>document.getElementById(Symbol())));
  row('수신자',error(()=>NodeList.prototype.item.call(els,0)),
      error(()=>HTMLCollection.prototype.item.call(all,1)),error(()=>document.getElementById.call(box,'a')));
  const getter=name=>Object.getOwnPropertyDescriptor(Element.prototype,name).get;
  row('다른 노드',error(()=>getter('children').call(l)),error(()=>getter('childElementCount').call(document)),
      error(()=>getter('nextElementSibling').call(l)),name(all.item(2147483648)),name(els.item(4294967295)));
  row('열거',Object.keys(all),Object.keys(els),0 in all,4 in all,0 in els,2 in els,
      Object.hasOwn(all,'1'),Object.hasOwn(els,'3'));
  row('쓰기',Reflect.set(all,0,b),Reflect.set(els,'0',b),Reflect.deleteProperty(all,'0'),
      Reflect.defineProperty(els,'0',{value:b}),all[0]===l,els[0]===a);
  row('반복',[...all.keys()],names(all.values()),[...all.entries()].map(([i,v])=>[i,name(v)]),
      typeof els.values,[...els].map(name));
  const seen=[],receiver={};
  all.forEach(function(value,index,list){seen.push([name(value),index,this===receiver,list===all]);},receiver);
  row('순회',seen);
  a.id='첫째';b.setAttribute('name','첫째');
  row('이름',els.namedItem('첫째')===a,els['첫째']===a,Object.keys(els),
    Object.hasOwn(els,'첫째'),'첫째' in els,els.namedItem('')===null,document.getElementById('첫째')===null);
  box.insertBefore(b,a);
  row('앞으로',names(all),names(els),els['첫째']===b,box.firstElementChild===b);
  b.removeAttribute('name');
  row('다음 이름',els['첫째']===a,els.namedItem('첫째')===a);
  b.id='item';
  row('충돌',typeof els.item,els.namedItem('item')===b,Object.hasOwn(els,'item'));
  b.id='8';
  row('숫자 이름',name(els[8]),els.namedItem('8')===b);
  b.id='01';
  row('문자 이름',els['01']===b,els.namedItem('01')===b);
  box.removeChild(b);
  row('제거',names(all),names(els),b.parentNode===null,name(b.previousSibling),b.isConnected,
      els.namedItem('01')===null,typeof els['01']);
  box.appendChild(b);
  c.id='아래';
  b.appendChild(c);
  row('깊이',names(els),els.namedItem('아래')===null,box.contains(c),c.isConnected);
  row('실패 보존',error(()=>c.appendChild(box)),error(()=>box.removeChild(c)),names(all),c.parentNode===b);
  const iterator=all.values();
  const first=iterator.next();
  box.removeChild(a);
  row('반복 중 변경',name(first.value),names(iterator),names(all));
  const visited=[];
  all.forEach((node,i)=>{if(i===0) box.appendChild(a);visited.push(name(node));});
  row('순회 중 변경',visited,names(all),names(els));
  row('변환 중 변경',name(els.item({valueOf(){box.insertBefore(a,b);return 0;}})),names(els));
  row('문서',document.children===document.children,document.children[0]===document.documentElement,
      document.firstElementChild===document.documentElement,document.lastElementChild===document.documentElement,
      document.childElementCount,document.isConnected,document.documentElement.isConnected);
  const saved=(()=>{const parent=document.createElement('div');parent.appendChild(document.createTextNode('보관'));return parent.childNodes;})();
  return {checks,later(){row('다음 작업',saved.length,saved[0].data,saved[0].parentNode.childNodes===saved);}};
}
