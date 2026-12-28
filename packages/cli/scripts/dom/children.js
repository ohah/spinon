function compareDom(){
  const checks=[];
  const row=(key,...values)=>checks.push([key,...values]);
  const err=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  const el=(name='div')=>document.createElement(name);
  const txt=value=>document.createTextNode(value);
  const shape=p=>Array.from(p.childNodes,v=>v.nodeType===3?v.data:'<'+v.localName+'>');
  const p=el(),q=el(),a=el('span'),b=txt('B'),c=el('p'),d=txt('D');
  const all=p.childNodes,elements=p.children;
  row('빈 호출',p.append()===undefined,p.prepend()===undefined,p.replaceChildren()===undefined);
  row('추가',p.append('처음',a,b,c,d,'')===undefined,shape(p),all[1]===a,elements[1]===c);
  const snapshot=p.querySelectorAll('*');
  row('앞에 넣기',p.prepend(1,'앞',false,null,undefined)===undefined,shape(p));
  p.replaceChildren(a,b,c,d);
  row('교체',shape(p),all===p.childNodes,elements===p.children);
  p.prepend(c,a,c);
  row('앞의 중복',shape(p),p.firstChild===a,c.nextSibling===b);
  p.append(d,c,b,c);
  row('뒤의 중복',shape(p),c.previousSibling===b);
  p.replaceChildren(a,b,c,d);
  row('기준점 이전',c.before(a,b,'앞')===undefined,shape(p));
  row('기준점 이후',a.after(b,c,'뒤')===undefined,shape(p));
  p.replaceChildren(a,b,c,d);
  b.before(d,b,c,'끝');
  row('자신을 포함한 이전',shape(p),b.previousSibling===d);
  p.replaceChildren(a,b,c,d);
  b.after(d,c,b,'끝');
  row('자신을 포함한 이후',shape(p),b.previousSibling===c);
  p.replaceChildren(a,b,c,d);
  row('연속 형제 이동',a.replaceWith(b,c,'사이')===undefined,shape(p),a.parentNode===null);
  b.replaceWith('앞',b,c,d,'뒤',b);
  row('자신을 다시 교체',shape(p),b===p.lastChild);
  b.replaceWith(b);
  row('자신만 교체',shape(p),b===p.lastChild);
  d.before();d.after();d.replaceWith();
  row('인수 없는 교체',shape(p),d.parentNode===null);
  row('제거',c.remove(Symbol())===undefined,c.remove()===undefined,c.parentNode,shape(p));
  const f=el();
  f.append(a,c);
  row('다른 부모',p.replaceChildren(c,a,'',b)===undefined,shape(p),shape(f),elements.length);
  row('정적 목록',snapshot.length,snapshot[0]===a,snapshot[1]===c,elements[0]===c);
  q.append(c);
  c.append(a);
  p.append(q,a);
  row('조상과 자손',shape(p),shape(c),a.parentNode===p,q.firstChild===c);
  c.append(a);
  p.prepend(a,q);
  row('자손과 조상',shape(p),shape(c),a.parentNode===p,q.firstChild===c);
  const loose=txt('분리');
  let conversions=0;
  loose.after({toString(){conversions++;return 'a';}},b);
  loose.before(b);loose.replaceWith(b);
  row('부모 없음',conversions,b.parentNode===p,loose.parentNode,shape(p));
  const moved=el();
  b.before({toString(){moved.append(b);return '왼쪽';}},'오른쪽');
  row('변환 중 부모 변경',shape(p),shape(moved),moved.lastChild===b);
  const order=[];
  const string=i=>({toString(){order.push(i);return String(i);}});
  b.after(string(1),string(2),string(3));
  row('변환 순서',[...order],shape(moved));
  row('실패한 변환',err(()=>moved.replaceChildren(a,string(4),Symbol())),[...order],shape(moved),a.parentNode===p);
  row('변환 중 예외',err(()=>moved.append('못씀',{toString(){b.remove();throw new RangeError();}})),shape(moved),b.parentNode);
  row('금지된 구조',err(()=>p.append(p)),err(()=>c.prepend(q)),err(()=>p.replaceChildren(document)),shape(p));
  row('문서 종류',document instanceof HTMLDocument,document.constructor===HTMLDocument,
    Object.getPrototypeOf(HTMLDocument.prototype)===Document.prototype,
    Object.prototype.toString.call(document),err(()=>new HTMLDocument()));
  row('수신자',document instanceof Document,document.constructor===Document,err(()=>Element.prototype.append.call(b)),err(()=>Document.prototype.append.call(p)),
    err(()=>CharacterData.prototype.remove.call(p)),err(()=>Element.prototype.after.call({})));
  row('인수 유형',err(()=>loose.before(Symbol())),err(()=>a.before(document)),err(()=>p.prepend(Symbol())));
  const fake=el(),t=txt('내부'),u=txt('끝');
  fake.append(t,u);
  for(const key of ['parentNode','nextSibling','before','nodeType']){
    Object.defineProperty(t,key,{get(){throw Error(key);}});
  }
  t.after('추가');
  row('가린 속성',fake.textContent,fake.childNodes.length,fake.firstChild===t,fake.lastChild===u);
  const utf=el();
  utf.append('','\ud800','\udc00','');
  row('문자열 경계',utf.childNodes.length,utf.childNodes[1].data.charCodeAt(0),utf.childNodes[2].data.charCodeAt(0));
  const root=document.documentElement;
  row('루트 제한',err(()=>document.append(el())),err(()=>document.prepend('문자열')),root===document.documentElement);
  const many=el(),long=el();
  many.append(...Array(128).fill(''));
  long.prepend('a'.repeat(524288),'나'.repeat(524288));
  row('경계',many.childNodes.length,long.firstChild.length,long.lastChild.length);
  if(typeof globalThis.spinon!=='undefined'){
    const version=()=>{
      const result=globalThis.spinon.__internal.commitDocumentBatch([]);
      return String(result.documentRevision)+'/'+String(result.renderTreeRevision);
    };
    if(err(()=>new Document())!=='TypeError')throw Error('두 번째 문서');
    const prior=version();
    if(err(()=>many.replaceChildren(...Array(129).fill('')))!=='QuotaExceededError'||
       err(()=>long.prepend('나'.repeat(1048576),'x'))!=='QuotaExceededError'||
       err(()=>c.replaceChildren(a,q))!=='HierarchyRequestError'||version()!==prior||
       a.parentNode!==p||many.childNodes.length!==128||long.childNodes.length!==2)throw Error('변경 거부');
  }
  let calls=0;
  a.addEventListener('test',()=>calls++);
  p.replaceChildren();
  row('전체 삭제',shape(p),all.length,elements.length,q.parentNode===null);
  q.prepend(a);
  return {checks,later(){
    a.dispatchEvent(new Event('test'));
    row('다음 작업',calls,a===q.firstChild,snapshot[0]===a,shape(q),all.length);
  }};
}
