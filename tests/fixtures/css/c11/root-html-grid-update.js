// 첫 사진을 두 열로 넓혀 뒤의 사진을 다음 칸으로 민다.
{
  const card = firstElementNamed(firstElementNamed(document.body, "div"), "div");
  if (card.id !== "first" || card.getAttribute("style") !== "grid-column:span 1") {
    throw new Error("첫 사진의 자리가 다릅니다");
  }
  card.setAttribute("style", "grid-column:span 2");
  if (card.getAttribute("style") !== "grid-column:span 2") {
    throw new Error("첫 사진의 자리를 변경할 수 없습니다");
  }
}
