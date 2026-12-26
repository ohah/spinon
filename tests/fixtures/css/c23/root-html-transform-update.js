// 숫자를 옮기고 그림을 처음 크기로 되돌린다. 누르던 항목에서 손을 떼고 다른 항목을 누른다.
// 스위치를 끄고 막대를 채운다. 창을 뒤로 물리고 아래의 판을 연다.
{
  const named = {};
  const collect = parent => {
    for (let node = parent.firstChild; node; node = node.nextSibling) {
      if (node.nodeType !== 1) continue;
      if (node.getAttribute("id")) named[node.getAttribute("id")] = node;
      collect(node);
    }
  };
  collect(document.body);
  const { count, view, cold, bean, done, dialog, sheet } = named;
  if (!count || !view || !cold || !bean || !named.switch || !done || !dialog || !sheet) throw new Error("장바구니를 찾을 수 없습니다");
  count.setAttribute("style", "transform:translate(calc(-50% + 6px),-40%) scale(1.25)");
  view.setAttribute("class", "view");
  cold.setAttribute("class", "press");
  bean.setAttribute("class", "");
  named.switch.setAttribute("class", "switch");
  done.setAttribute("style", "transform:translateX(-20%)");
  dialog.setAttribute("class", "dialog back");
  sheet.setAttribute("class", "sheet open");
  if (cold.getAttribute("class") !== "press" || sheet.getAttribute("class") !== "sheet open") throw new Error("장바구니를 바꿀 수 없습니다");
}
