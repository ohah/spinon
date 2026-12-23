// 카드를 더 투명하게 해서 뒤의 색이 비친다. 자리는 그대로다.
{
  const section = firstElementNamed(document.body, "section");
  const card = section === null ? null : firstElementNamed(section, "p");
  const style = "background-color:rgb(255 255 255 / .25)";
  if (card === null || card.id !== "card") throw new Error("카드를 찾을 수 없습니다");
  card.setAttribute("style", style);
  if (card.getAttribute("style") !== style) throw new Error("카드의 색을 바꿀 수 없습니다");
}
