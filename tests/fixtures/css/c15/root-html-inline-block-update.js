// 새 잎이 난 것을 알린다. 넘친 꼬리표가 다음 줄로 넘어가고 아래의 카드가 내려가야 한다.
{
  const title = firstElementNamed(document.body, "h1");
  const card = firstElementNamed(document.body, "article");
  const count = title && firstElementNamed(title, "span");
  let tag = card && firstElementNamed(card, "span");
  while (tag && tag.id !== "tag") tag = tag.nextSibling;
  if (!count || count.id !== "count" || !tag) throw new Error("꼬리표를 찾을 수 없습니다");
  tag.setAttribute("class", "tag");
  count.setAttribute("style", "min-width:32px;background:#2f855a");
  if (tag.getAttribute("class") !== "tag") throw new Error("꼬리표를 보이게 할 수 없습니다");
}
