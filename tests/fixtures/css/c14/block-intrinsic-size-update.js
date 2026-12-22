// 카드의 너비 키워드를 바꿔 안쪽 블록의 줄 수, 옆 표식과 다음 행의 위치를 비교한다.
{
  const card = firstElementNamed(firstElementNamed(document.body, "div"), "div");
  if (card.id !== "first" || card.getAttribute("style") !== "width:min-content") {
    throw new Error("첫 카드의 너비 스타일이 다릅니다");
  }
  card.setAttribute("style", "width:max-content");
  if (card.getAttribute("style") !== "width:max-content") {
    throw new Error("첫 카드의 너비를 변경할 수 없습니다");
  }
}
