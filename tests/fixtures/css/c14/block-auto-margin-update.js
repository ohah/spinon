// 가운데에 놓인 첫 카드를 오른쪽 끝으로 옮긴다.
{
  const card = firstElementNamed(firstElementNamed(document.body, "div"), "div");
  if (card.id !== "first" || card.getAttribute("style") !== "width:120px;margin:0 auto") {
    throw new Error("첫 카드의 여백이 다릅니다");
  }
  card.setAttribute("style", "width:120px;margin:0 0 0 auto");
  if (card.getAttribute("style") !== "width:120px;margin:0 0 0 auto") {
    throw new Error("첫 카드의 여백을 변경할 수 없습니다");
  }
}
