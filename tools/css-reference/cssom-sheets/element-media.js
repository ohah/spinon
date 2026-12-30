function compareSheets() {
  const rows = [], row = (...v) => rows.push(v);
  const node = document.createElement("style");
  node.media = "PRINT";
  node.textContent = ".box { width: 81px }";
  document.head.appendChild(node);
  const s = node.sheet, m = s.media;
  row("요소 매체 제공", m instanceof MediaList);
  if (!m) { node.remove(); return rows; }
  const report = (label) => row(label, node.media, node.getAttribute("media"), m.mediaText,
    s.media === m, s === node.sheet, s.ownerNode === node, s.disabled, s.cssRules.length);
  report("초기");
  s.media = "screen";
  report("시트 대입");
  node.media = "PRINT";
  report("같은 속성");
  node.setAttribute("media", "print, screen");
  report("두 조건");
  m.deleteMedium("print");
  report("조건 삭제");
  m.appendMedium("print");
  report("조건 추가");
  s.insertRule(".a { color: red }", 0);
  s.disabled = true;
  node.media = "all";
  report("비활성 중 대입");
  s.media = "  screen AND (min-width: 10px)  ";
  s.disabled = false;
  report("활성");
  node.removeAttribute("media");
  report("속성 제거");
  s.media = "print";
  node.removeAttribute("media");
  report("없는 속성 제거");
  node.media = "screen";
  node.media = "Print";
  report("속성 두 번");
  s.media = null;
  report("목록 비우기");
  node.media = "screen";
  node.remove();
  report("분리");
  node.media = "print";
  document.head.appendChild(node);
  const next = node.sheet, nextList = next.media;
  report("다시 연결");
  m.appendMedium("all");
  row("이전 목록", m.mediaText, nextList.mediaText, next !== s, nextList !== m,
    next.cssRules.length, next.ownerNode === node);
  nextList.mediaText = "all";
  node.textContent = ".box { width: 63px }";
  row("원문 교체", next.ownerNode === null, next.media === nextList, nextList.mediaText,
    node.sheet.media.mediaText, node.sheet !== next, node.media);
  node.media = "    ";
  row("공백", node.sheet.media.mediaText, node.sheet.media.length);
  node.media = "??";
  row("잘못된 조건", node.sheet.media.mediaText, node.sheet.media.length);
  node.remove();
  return rows;
}
