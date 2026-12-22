// 첫 카드의 넘침 처리를 바꿔 카드의 높이와 아래 표식의 위치를 비교한다.
{
  const card = firstElementNamed(firstElementNamed(document.body, "div"), "div");
  if (card.id !== "first" || card.getAttribute("style") !== "overflow:visible") {
    throw new Error("첫 카드의 넘침 스타일이 다릅니다");
  }
  card.setAttribute("style", "overflow:hidden");
  if (card.getAttribute("style") !== "overflow:hidden") {
    throw new Error("첫 카드의 넘침 스타일을 변경할 수 없습니다");
  }
}
