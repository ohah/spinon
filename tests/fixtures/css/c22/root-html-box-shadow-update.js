// 카드를 더 높이 띄운다. 그림자만 바뀌고 상자는 움직이지 않는다.
{
  const card = firstElementNamed(document.body, "article");
  const style = "box-shadow:0 2px 4px rgb(20 42 70 / .3),0 18px 32px -6px rgb(20 42 70 / .6)";
  if (card === null || card.id !== "card") throw new Error("카드를 찾을 수 없습니다");
  card.setAttribute("style", style);
  if (card.getAttribute("style") !== style) throw new Error("카드의 그림자를 바꿀 수 없습니다");
}
