function compareSheets(){
 const rows=[],row=(...v)=>rows.push(v),att=fn=>{try{return fn()}catch(e){return e.name}};
 const node=document.createElement('style');
 node.media='screen';node.textContent='p{width: 12px}';document.head.appendChild(node);
 const s=node.sheet,m=s.media,rule=s.cssRules[0];
 row('위치',Object.hasOwn(StyleSheet.prototype,'media'),Object.hasOwn(CSSStyleSheet.prototype,'media'));
 const d=Object.getOwnPropertyDescriptor(StyleSheet.prototype,'media')||Object.getOwnPropertyDescriptor(CSSStyleSheet.prototype,'media');
 row('잘못된 호출',att(()=>d.get.call({})),att(()=>d.set.call({},'all')));
 s.media={toString(){node.media='print';return 'screen, PRINT'}};
 row('재진입',m.mediaText,node.media,s.cssRules[0]===rule);
 row('예외',att(()=>{m.mediaText={toString(){node.media='screen';throw new RangeError()}}}),m.mediaText,node.media);
 s.media='print';
 const clone=node.cloneNode(true);
 document.head.appendChild(clone);
 row('복제',node.media,m.mediaText,clone.media,clone.sheet.media.mediaText,s!==clone.sheet);
 s.media={toString(){node.textContent='p {width: 30px}';return 'all'}};
 row('교체 중 편집',s.ownerNode===null,s.media===m,m.mediaText,node.sheet.media.mediaText,node.sheet!==s);
 const list=node.sheet.media;
 list.mediaText='print,screen';node.removeAttributeNS(null,'media');
 row('이름공간 삭제',node.hasAttribute('media'),list.mediaText);
 list.mediaText='screen';node.toggleAttribute('media',true);
 row('토글',node.media,list.mediaText);
 list.mediaText='print';node.toggleAttribute('media',true);
 row('유지',node.media,list.mediaText);
 list.mediaText='screen';node.toggleAttribute('media',false);
 row('해제',node.hasAttribute('media'),list.mediaText);
 node.remove();clone.remove();
 return rows;
}
