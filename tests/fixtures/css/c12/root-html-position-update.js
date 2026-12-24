// 가운데 카드를 왼쪽으로 옮기고 맨 위로 올린다. 원래 자리는 비어 있고 다음 카드를 가려야 한다.
{
  const park = firstElementNamed(firstElementNamed(document.body, "section"), "figure");
  const style = "z-index:1;left:-20px";
  if (park === null || park.id !== "park") throw new Error("공원 카드를 찾을 수 없습니다");
  park.setAttribute("style", style);
  if (park.getAttribute("style") !== style) throw new Error("카드를 올릴 수 없습니다");
}
