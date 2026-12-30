async function compareDom(change) {
  const checks=[];
  const box=document.getElementById('box'),style=getComputedStyle(box);
  const family='font-family';
  const attempt=fn=>{try{return fn();}catch(e){return e.name;}};
  function capture(){
    const list=Array.from(style),index=list.indexOf(family);
    const names=list.filter(x=>['font-family','font-size','font-style','font-weight'].includes(x));
    const empty=document.getElementById('empty'),large=getComputedStyle(empty);
    const value=large.fontFamily;
    return [
      ['계산',style.getPropertyValue(family),style[family],style.fontFamily],
      ['대문자',style.getPropertyValue('FONT-FAMILY'),style.getPropertyValue('fontFamily')],
      ['우선순위',style.getPropertyPriority(family),style.cssText,box.style.fontFamily],
      ['이름',...names],
      ['번호',index>=0,style.item(index),style[index],list.lastIndexOf(family)===index],
      ['부모',getComputedStyle(box.parentNode).fontFamily],
      ['숨김',getComputedStyle(document.getElementById('hidden')).fontFamily],
      ['긴 이름',value?.length,value==='abc'.repeat(691)+'😀',large.width,empty.getBoundingClientRect().height],
      ['쓰기',attempt(()=>style.fontFamily='serif'),attempt(()=>style.removeProperty(family)),style.fontFamily],
    ];
  }
  for(const [label,next] of [['처음',false],['변경',true],['복원',false]]){
    if(label!=='처음')change(next);
    for(let n=0;;n++){
      if(n===100)throw Error('제출 대기');
      await new Promise(done=>setTimeout(done,24));
      if(box.className!==(next?'next':'start'))continue;
      try{
        for(const [key,...values] of capture())checks.push([label+' '+key,...values]);
        break;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
  }
  const element=document.createElement('div'),inline=element.style;
  const detached=getComputedStyle(element);
  checks.push(['분리',detached.fontFamily,detached[family],detached.getPropertyValue(family)]);
  const save=key=>checks.push([key,inline.fontFamily,inline[family],inline.getPropertyValue('FONT-FAMILY'),
    inline.getPropertyPriority(family),inline.cssText,inline.length,inline.item(0)]);
  inline.fontFamily='"Arial", Times New Roman, sans-serif';
  save('이름 목록');
  inline[family]='"A,B", "two  spaces", "한글", "serif", serif';
  save('인용');
  inline.setProperty(family,'"a\\"b", "c\\\\d", "123", "foo-bar", system-ui','important');
  save('이스케이프');
  inline.fontFamily='two, ,three';
  save('오류 뒤 유지');
  checks.push(['제거',inline.removeProperty(family),inline.fontFamily,inline.cssText,inline.length]);
  inline.cssText='font-family: "Courier New", "Georgia", monospace; color: red;';
  save('전체 선언');
  inline.fontFamily=null;
  save('초기화');
  return {checks};
}
