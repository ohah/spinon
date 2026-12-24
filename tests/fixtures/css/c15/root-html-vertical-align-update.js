// 꼬리표를 줄의 아래로 내리고 물의 양을 올린다. 두 번째 줄이 높아지고 아래의 카드가 내려가야 한다.
{
  const first = firstElementNamed(document.body, "article");
  const line = first && firstElementNamed(first, "p");
  const badge = line && firstElementNamed(line, "span");
  let second = first && first.nextSibling;
  while (second && second.id !== "water") second = second.nextSibling;
  const water = second && firstElementNamed(second, "p");
  const amount = water && firstElementNamed(water, "span");
  if (!badge || badge.id !== "badge" || !amount || amount.id !== "amount") throw new Error("옮길 글을 찾을 수 없습니다");
  badge.setAttribute("style", "vertical-align:bottom;background:#2f855a");
  amount.setAttribute("style", "vertical-align:16px");
  if (amount.getAttribute("style") !== "vertical-align:16px") throw new Error("글을 옮길 수 없습니다");
}
