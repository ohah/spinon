// 카드의 두 모서리만 크게 둥글린다. 상자의 자리는 그대로다.
{
  const card = firstElementNamed(document.body, "section");
  const style = "border-radius:4px 40px";
  if (card === null || card.id !== "card") throw new Error("카드를 찾을 수 없습니다");
  card.setAttribute("style", style);
  if (card.getAttribute("style") !== style) throw new Error("카드의 모서리를 바꿀 수 없습니다");
}
