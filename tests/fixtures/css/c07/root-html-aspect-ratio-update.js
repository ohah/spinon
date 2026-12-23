// 첫 영상의 비율을 바꿔 아래의 상자를 모두 27px 내린다.
{
  const card = firstElementNamed(firstElementNamed(document.body, "div"), "div");
  if (card.id !== "first" || card.getAttribute("style") !== "width:144px;aspect-ratio:16 / 9") {
    throw new Error("첫 영상의 비율이 다릅니다");
  }
  card.setAttribute("style", "width:144px;aspect-ratio:4 / 3");
  if (card.getAttribute("style") !== "width:144px;aspect-ratio:4 / 3") {
    throw new Error("첫 영상의 비율을 변경할 수 없습니다");
  }
}
