function compareSheets() {
  const rows=[],row=(...values)=>rows.push(values);
  const list=document.styleSheets;
  row('목록 제공',list!=null);
  if(!list)return rows;
  const head=document.head,body=document.body,first=head.querySelector('style');
  const initial=first.sheet;
  const style=document.createElement('style');
  const css='p{width:20px;color:red} #a, b{height:8px}';
  const state=name=>row(name,list.length,style.sheet?.ownerNode===style,style.sheet===null,
      list.item(0)===initial,list.item(1)===style.sheet);
  style.textContent=css;
  state('분리');
  head.appendChild(style);
  state('연결');
  const old=style.sheet,rules=old.cssRules,one=rules[0],two=rules.item(1);
  row('표기',one.cssText,two.cssText,one.selectorText,two.selectorText,one.type,two.type);
  row('규칙',rules===old.rules,rules===old.cssRules,one===rules.item(0),two===rules[1],
      one.parentRule,one.parentStyleSheet===old,one instanceof CSSStyleRule,
      CSSRule.STYLE_RULE,Array.from(rules).length,rules.item(-1),rules[2]===undefined);
  row('순서',Object.keys(list),Array.from(list).map(s=>s.ownerNode.nodeName),
      list.item(4294967297)===old,list.item(-1),list.item(2),list[2]===undefined);
  style.setAttribute('title','두 번째');
  style.setAttribute('media','screen');
  row('제목',old===style.sheet,old.title,style.title,style.media,old.ownerNode===style);
  style.id='sheet';
  body.setAttribute('class','next');
  row('무관한 변경',old===style.sheet,initial===first.sheet,old.cssRules[0]===one);
  style.textContent=css;
  const replacement=style.sheet;
  row('같은 원문',old!==replacement,old.ownerNode,old.title,rules===old.cssRules,
      rules[0]===one,one.parentStyleSheet===old,one.cssText,replacement.cssRules[0]!==one);
  const text=style.firstChild;
  text.data=text.data;
  row('같은 데이터',replacement!==style.sheet,replacement.ownerNode);
  const previous=style.sheet;
  text.data='p{height:17px}';
  row('데이터 변경',previous.ownerNode,previous.cssRules.length,style.sheet.cssRules.length,
      style.sheet.cssRules[0].cssText);
  const active=style.sheet;
  style.setAttribute('type','application/json');
  state('데이터 블록');
  row('예전 규칙',active.ownerNode,active.cssRules[0].cssText);
  style.setAttribute('type','TEXT/CSS');
  state('다시 적용');
  const typed=style.sheet;
  style.setAttribute('type','TEXT/CSS');
  row('같은 타입',typed!==style.sheet,typed.ownerNode,style.type);
  const before=style.sheet;
  head.insertBefore(style,first);
  row('앞으로',before.ownerNode,style.sheet!==before,list[0]===style.sheet,list[1]===initial);
  const moved=style.sheet;
  head.appendChild(style);
  row('뒤로',moved.ownerNode,list[0]===initial,list[1]===style.sheet);
  const removed=style.sheet;
  head.removeChild(style);
  head.appendChild(style);
  row('중간 조회 없이 재연결',removed.ownerNode,style.sheet!==removed,removed.cssRules[0].cssText);
  const holder=document.createElement('div');
  body.appendChild(holder);
  holder.appendChild(style);
  const nested=style.sheet;
  body.removeChild(holder);
  state('조상 분리');
  body.appendChild(holder);
  row('조상 재연결',style.sheet!==nested,nested.ownerNode,style.sheet.ownerNode===style);
  const clone=style.cloneNode(true);
  row('복제 전',clone instanceof HTMLStyleElement,clone.sheet,clone.textContent);
  holder.appendChild(clone);
  row('복제 후',list.length,clone.sheet!==style.sheet,list[2]===clone.sheet,
      clone.sheet.cssRules[0].cssText);
  const saved=clone.sheet;
  holder.removeChild(clone);
  clone.textContent='b { height: 31px; }';
  row('복제본 분리',saved.ownerNode,saved.cssRules[0].cssText,clone.sheet);
  const last=style.sheet;
  style.textContent='';
  row('빈 시트',last.ownerNode,style.sheet.cssRules.length,list.length);
  style.textContent='/* } */ .a { color: blue }\n@media screen { div { width: 8px } }';
  const final=style.sheet.cssRules;
  row('미디어',final.length,final[0].selectorText,final[1].type,CSSRule.MEDIA_RULE,final[1].parentStyleSheet===style.sheet);
  body.removeChild(holder);
  row('정리',list===document.styleSheets,list.length,initial===list[0],style.sheet);
  return rows;
}
