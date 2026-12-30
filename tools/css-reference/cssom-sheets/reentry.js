function compareSheets() {
  const rows=[],style=document.createElement('style');
  style.textContent='p{} b{}';
  document.head.appendChild(style);
  const sheet=style.sheet,rules=sheet.cssRules,first=rules[0],last=rules[1];
  const shifted=rules.item({valueOf(){sheet.deleteRule(0);return 0;}});
  rows.push(['번호 변환 중 삭제',shifted===last,first.parentStyleSheet,rules.length]);
  const added=rules.item({valueOf(){sheet.insertRule('a{}',1);return 1;}});
  rows.push(['번호 변환 중 추가',added===rules[1],added?.selectorText,rules.length]);
  const index=sheet.insertRule('i{}',{valueOf(){sheet.deleteRule(1);return rules.length;}});
  rows.push(['삽입 중 삭제',index,rules.length,rules[1].selectorText,added?.parentStyleSheet]);
  sheet.deleteRule({valueOf(){sheet.insertRule('u{}');return 1;}});
  rows.push(['삭제 중 삽입',last.parentStyleSheet,rules.length,rules[0].selectorText,rules[1].selectorText]);
  style.remove();
  return rows;
}
