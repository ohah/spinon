function compareDom(){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const error=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  const el=(name='div')=>document.createElement(name);
  const text=value=>document.createTextNode(value);
  const shape=node=>Array.from(node.childNodes,n=>n.nodeName);
  const parent=el(),a=parent.appendChild(el());
  a.id='copy';
  a.className='a b';
  a.setAttribute('data-empty','');
  a.setAttribute('data-kind','한글🚉');
  a.setAttribute('style','color: red');
  const start=a.appendChild(text('첫'));
  const middle=a.appendChild(el('p'));
  const leaf=middle.appendChild(el('span'));
  leaf.setAttribute('title','글');
  leaf.appendChild(text('내용'));
  middle.appendChild(text(''));
  a.appendChild(text('끝'));
  const shallow=a.cloneNode();
  row('기본',shallow===a,shallow.isSameNode(a),shallow.isEqualNode(a),shallow.nodeType,shallow.nodeName);
  row('분리',shallow.ownerDocument===document,shallow.parentNode===null,shallow.isConnected,
    shallow.getRootNode()===shallow,a.parentNode===parent);
  row('속성',shallow.id,shallow.className,shallow.getAttribute('data-empty'),
    shallow.getAttribute('data-kind'),shallow.getAttribute('style'),shallow.getAttribute('missing'));
  row('얕은 복제',[undefined,null,false,0,''].map(v=>a.cloneNode(v).childNodes.length));
  row('불리언',[true,1,'false',{valueOf(){throw Error('변환');}}].map(v=>a.cloneNode(v).childNodes.length));
  const b=a.cloneNode(true),p=b.firstChild.nextSibling,copyLeaf=p.firstChild;
  row('깊은 복제',a.isEqualNode(b),b.isEqualNode(a),b.parentNode===null,b.isConnected,b.textContent);
  row('자식',shape(b),shape(p),shape(copyLeaf),p.lastChild.length,copyLeaf.getAttribute('title'));
  row('새 객체',p!==middle,copyLeaf!==leaf,b.firstChild!==start,p.ownerDocument===document,
    p.parentNode===b,copyLeaf.parentNode===p,b.firstChild===p.previousSibling);
  row('목록',a.childNodes!==b.childNodes,a.children!==b.children,a.classList!==b.classList,
    a.style!==b.style,b.style.color);
  const direct=start.cloneNode();
  row('문자열',start.isEqualNode(direct),direct.data,direct.parentNode===null,direct.ownerDocument===document);
  const lone=text('\ud800\0\udfff');
  const units=lone.cloneNode(true);
  row('UTF-16',units.isEqualNode(lone),units.length,[0,1,2].map(i=>units.data.charCodeAt(i)));
  const attr=el();
  attr.setAttribute('data-lone','\ud800');
  row('속성 단위',attr.cloneNode().getAttribute('data-lone').charCodeAt(0),attr.isEqualNode(attr.cloneNode()));
  a.custom=17;
  let handlers=0;
  a.addEventListener('copycheck',()=>handlers++);
  const isolated=a.cloneNode(true);
  isolated.dispatchEvent(new Event('copycheck'));
  row('외부 값',isolated.custom===undefined,handlers,a.isEqualNode(isolated));
  a.dispatchEvent(new Event('copycheck'));
  row('원본 구독',handlers,isolated.isEqualNode(a));
  b.classList.remove('b');
  b.style.color='blue';
  copyLeaf.firstChild.data='수정';
  row('사본 수정',b.className,b.style.color,b.textContent,a.className,a.style.color,a.textContent,a.isEqualNode(b));
  a.removeAttribute('data-kind');
  middle.removeChild(leaf);
  row('원본 수정',a.textContent,b.getAttribute('data-kind'),b.textContent,isolated.textContent);
  const x=el(),y=el();
  x.setAttribute('id','a');x.setAttribute('name','b');
  y.setAttribute('name','b');y.setAttribute('id','a');
  row('속성 순서',x.isEqualNode(y),x===y,x.isSameNode(y));
  y.setAttribute('name','B');
  row('속성 값',x.isEqualNode(y));
  y.removeAttribute('name');y.setAttribute('data-name','b');
  row('속성 이름',x.isEqualNode(y));
  row('이름과 종류',el().isEqualNode(el('p')),el().isEqualNode(text('')),text('a').isEqualNode(text('b')));
  const f=el(),g=el();
  f.appendChild(text('a'));f.appendChild(text('b'));g.appendChild(text('ab'));
  row('텍스트 경계',f.textContent===g.textContent,f.isEqualNode(g));
  f.normalize();
  row('병합',f.isEqualNode(g));
  g.appendChild(text(''));
  row('빈 텍스트',f.isEqualNode(g),g.isEqualNode(f));
  const z=isolated.cloneNode(true);
  z.appendChild(z.firstChild);
  row('형제 순서',z.isEqualNode(isolated),shape(z),z.textContent);
  const r=el().appendChild(isolated.cloneNode(true));
  row('부모 제외',r.isEqualNode(isolated),r.parentNode!==isolated.parentNode);
  r.firstChild.nextSibling.firstChild.setAttribute('title','다른 글');
  row('하위 속성',r.isEqualNode(isolated));
  row('문서',document.isEqualNode(document),document.isEqualNode(a),a.isEqualNode(document));
  row('비어 있음',a.isEqualNode(null),a.isEqualNode(undefined),a.isEqualNode(a));
  row('타입',error(()=>a.isEqualNode()),error(()=>a.isEqualNode({})),
    error(()=>Node.prototype.isEqualNode.call({},a)),error(()=>Node.prototype.cloneNode.call({})));
  const tricky=el('span');
  tricky.appendChild(text('숨김'));
  for(const key of ['childNodes','nodeName','attributes','firstChild','textContent','getAttribute']){
    Object.defineProperty(tricky,key,{get(){throw Error(key);}});
  }
  const hidden=tricky.cloneNode(true);
  row('덮어쓴 속성',tricky.isEqualNode(hidden),hidden.textContent,hidden.localName);
  return {checks,later(){
    row('다음 작업',copyLeaf===p.firstChild,handlers,b.textContent,isolated.textContent,
      hidden.isEqualNode(tricky),direct.parentNode===null);
  }};
}
