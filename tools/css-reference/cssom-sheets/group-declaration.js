function compareSheets() {
  const rows=[],row=(...values)=>rows.push(values);
  const sheet=new CSSStyleSheet();
  sheet.replaceSync('.page { container-type: inline-size; container-name: panel; width: 230px } @container panel (min-width: 200px) { p {width: 76px} }');
  const [page,group]=sheet.cssRules,style=page.style;
  style.width='180px';
  const kept=style.getPropertyValue('container-name')==='panel'&&style.getPropertyValue('container-type')==='inline-size';
  row('기준 상자 선언 유지',kept);
  if(!kept)return rows;
  function read(label,d) {
    row(label,d.getPropertyValue('container-name'),d.getPropertyValue('container-type'),
        d.getPropertyPriority('container-type'),d.width,d.getPropertyValue('height'));
  }
  read('축소',style);
  style.width='220px';
  read('확대',style);
  row('그룹',sheet.cssRules[1]===group,group.conditionText,group.cssRules[0].style.width);
  style.setProperty('container-type','size','important');
  style.setProperty('container-name','panel detail');
  read('우선순위',style);
  style.setProperty('container-type','size; display: none');
  read('거부',style);
  row('이름 제거',style.removeProperty('container-name'));
  read('제거 뒤',style);
  const element=document.createElement('div');
  element.setAttribute('style','container: card / inline-size; height: 10cqw; width: 30px');
  const d=element.style;
  read('인라인',d);
  d.width='60px';
  read('인라인 편집',d);
  d.cssText='container: box / size; height: 1cqh; width: 100px';
  read('교체',d);
  return rows;
}
