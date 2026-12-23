// 쿠폰의 테두리를 점으로 바꾼다. 너비가 같으므로 상자는 움직이지 않는다.
{
  const card = firstElementNamed(document.body, "article");
  const style = "border-style:dotted;border-color:#244878";
  if (card === null || card.id !== "card") throw new Error("쿠폰을 찾을 수 없습니다");
  card.setAttribute("style", style);
  if (card.getAttribute("style") !== style) throw new Error("쿠폰의 테두리를 바꿀 수 없습니다");
}
