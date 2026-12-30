function compareSheets(){
  const rows=[],row=(...values)=>rows.push(values);
  const err=f=>{try{f();return '성공';}catch(e){return [e.name,e.code??0];}};
  const actions=[];
  const a=new CSSStyleSheet(new Proxy({media:'SCREEN, print, screen',baseURL:'https://example.org/dir/',disabled:0},
    {get(o,k){actions.push(String(k));return o[k];}}));
  const m=a.media;
  row('옵션 순서',actions,a.href,a.disabled,m===a.media,m instanceof MediaList,Object.prototype.toString.call(m));
  row('목록',m.mediaText,String(m),m.length,m.item(0),m[1],m.item(10),m[10]===undefined,Array.from(m));
  row('함수',m.appendMedium.length,m.deleteMedium.length,m.item.length,err(()=>new MediaList()),err(()=>m.item()),err(()=>m.deleteMedium()));
  const b=new CSSStyleSheet({media:m});
  row('목록 전달',b.media===m,b.media.mediaText);
  m.appendMedium('print');row('중복',m.mediaText);
  m.appendMedium('screen, print');row('여러 항목',m.mediaText);
  m.appendMedium(' (min-width: 200px) ');row('추가',m.mediaText,b.media.mediaText);
  row('삭제',err(()=>m.deleteMedium('screen')),m.mediaText);
  row('없음',err(()=>m.deleteMedium('speech')),err(()=>m.deleteMedium('print, print')),m.mediaText);
  m.mediaText='not screen, invalid ???, (orientation: LANDSCAPE)';
  row('구문',m.mediaText,m.length,m[2]);
  a.media='screen';
  row('전달',m.mediaText,a.media===m);
  m.mediaText=null;
  row('널',m.mediaText,m.length,new CSSStyleSheet({media:null}).media.mediaText);
  m.appendMedium('');
  row('빈 입력',m.mediaText,m.length,err(()=>m.deleteMedium('')));
  row('잘못된 옵션',err(()=>new CSSStyleSheet({media:Symbol()})),err(()=>new CSSStyleSheet({baseURL:Symbol()})),err(()=>new CSSStyleSheet({baseURL:'http://['})));
  a.replaceSync('@media print { p{width:11px} }');
  const r=a.cssRules[0],rm=r.media;
  row('조건',rm===r.media,rm.mediaText,r.conditionText);
  rm.appendMedium('screen');
  row('목록 수정',r.conditionText,rm.mediaText);
  r.media='all';
  row('그룹 대입',r.conditionText,rm.mediaText,r.media===rm);
  return rows;
}
