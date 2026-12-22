// 첫 카드의 최대 높이를 늘려 두 줄로 나뉜 세로 Flex가 한 줄이 되는지 비교한다.
{
  const card = firstElementNamed(firstElementNamed(document.body, "div"), "div");
  if (card.id !== "first" || card.getAttribute("style") !== "max-height:72px") {
    throw new Error("첫 카드의 최대 높이가 다릅니다");
  }
  card.setAttribute("style", "max-height:100px");
  if (card.getAttribute("style") !== "max-height:100px") {
    throw new Error("첫 카드의 최대 높이를 변경할 수 없습니다");
  }
}
