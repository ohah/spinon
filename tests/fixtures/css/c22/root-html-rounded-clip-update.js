// 카드의 위쪽 모서리만 크게 둥글린다. 사진도 같은 모서리에서 잘린다.
{
  const card = firstElementNamed(document.body, "article");
  const style = "border-radius:64px 64px 8px 8px";
  if (card === null || card.id !== "card") throw new Error("카드를 찾을 수 없습니다");
  card.setAttribute("style", style);
  if (card.getAttribute("style") !== style) throw new Error("카드의 모서리를 바꿀 수 없습니다");
}
