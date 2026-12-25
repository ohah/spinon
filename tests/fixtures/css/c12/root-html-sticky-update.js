// 머리글을 낮추고 마지막 주문을 늘린다. 날짜는 낮아진 머리글 바로 아래에 붙어야 한다.
{
  document.body.setAttribute("class", "compact");
  let section = null;
  for (let node = firstElementNamed(document.body, "section"); node; node = node.nextSibling) {
    if (node.localName === "section") section = node;
  }
  let last = null;
  for (let node = firstElementNamed(section, "article"); node; node = node.nextSibling) {
    if (node.localName === "article") last = node;
  }
  if (!last) throw new Error("마지막 주문을 찾을 수 없습니다");
  last.setAttribute("class", "big");
  if (document.body.getAttribute("class") !== "compact" || last.getAttribute("class") !== "big") throw new Error("주문 내역을 바꿀 수 없습니다");
}
