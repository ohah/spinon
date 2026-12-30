async function compareDom(change) {
  const checks=[];
  const row=(...args)=>checks.push(args);
  const attempt=fn=>{try{return fn();}catch(e){return e.name;}};
  const list=document.styleSheets;
  row('목록 제공',list!=null);
  if(!list)throw Error('styleSheets 누락');
  const element=document.querySelector('style'),sheet=element.sheet,rules=sheet.cssRules;
  const index=Array.from(list).indexOf(sheet);
  row('목록',list===document.styleSheets,list instanceof StyleSheetList,
      Object.prototype.toString.call(list),index>=0,list.item(index)===sheet,list[index]===sheet);
  row('번호',list.item(-1),list.item(list.length),list[list.length]===undefined,
      list.item(4294967296)===list[0],index in list,Object.keys(list).includes(String(index)));
  const d=Object.getOwnPropertyDescriptor(list,String(index));
  row('서술자',d.writable,d.configurable,d.enumerable,d.value===sheet);
  row('타입',element instanceof HTMLStyleElement,element instanceof Element,
      sheet instanceof StyleSheet,sheet instanceof CSSStyleSheet,element.sheet===sheet);
  row('소유',sheet.ownerNode===element,sheet.ownerRule,sheet.parentStyleSheet,
      sheet.type,sheet.href,sheet.title,sheet.disabled);
  row('규칙 목록',rules===sheet.cssRules,rules===sheet.rules,rules instanceof CSSRuleList,
      rules.length>0,Array.from(rules).length===rules.length,rules.item(-1),rules[rules.length]===undefined);
  const rule=Array.from(rules).find(r=>r.selectorText==='#box');
  row('선택자',rule instanceof CSSRule,rule instanceof CSSStyleRule,rule?.type,
      rule?.parentStyleSheet===sheet,rule?.parentRule,rule?.selectorText);
  row('인수',attempt(()=>list.item()),attempt(()=>list.item(Symbol())),
      attempt(()=>rules.item()),attempt(()=>list.item.call({},0)),attempt(()=>new StyleSheetList()));
  const fresh=document.createElement('style');
  fresh.textContent='p { color: red }';
  const clone=element.cloneNode(true);
  row('분리',fresh instanceof HTMLStyleElement,fresh.sheet,clone instanceof HTMLStyleElement,
      clone.sheet,document.createElement('div').sheet===undefined);
  row('철자',document.createElement('STYLE') instanceof HTMLStyleElement,
      document.createElementNS('http://www.w3.org/1999/xhtml','STYLE') instanceof HTMLStyleElement);
  for(const [name,next] of [['변경',true],['복원',false]]){
    change(next);
    for(let n=0;;n++){
      if(n===100)throw Error('제출 대기');
      await new Promise(done=>setTimeout(done,24));
      const box=document.getElementById('box');
      if(box.className!==(next?'next':'start'))continue;
      try{
        row(name,getComputedStyle(box).width,list[index]===sheet,element.sheet===sheet,
            sheet.ownerNode===element,rules===sheet.cssRules,Array.from(rules).includes(rule));
        break;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
  }
  return {checks};
}
