// 목록을 낮추고 마지막 메뉴를 늘린다. 목록 아래의 상자는 위로 옮겨지고, 목록은 새 끝까지 움직여야 한다.
{
  const list = firstElementNamed(document.body, "ul");
  if (!list) throw new Error("목록을 찾을 수 없습니다");
  let last = null;
  for (let node = firstElementNamed(list, "li"); node; node = node.nextSibling) {
    if (node.localName === "li") last = node;
  }
  list.setAttribute("class", "short");
  last.setAttribute("class", "big");
  if (list.getAttribute("class") !== "short" || last.getAttribute("class") !== "big") throw new Error("목록을 바꿀 수 없습니다");
}
