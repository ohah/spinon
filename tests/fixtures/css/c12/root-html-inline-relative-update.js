// 표시를 글 옆으로 내리고 둘째 꼬리표를 앞으로 꺼낸다. 손잡이는 왼쪽으로 옮기고 품절을 푼다.
{
  const heading = firstElementNamed(document.body, "h1");
  const badge = firstElementNamed(heading, "span");
  const article = firstElementNamed(document.body, "article");
  const rows = [];
  for (let node = firstElementNamed(article, "p"); node; node = node.nextSibling) {
    if (node.localName === "p") rows.push(node);
  }
  const [, tags, , bar, coffee] = rows;
  const first = firstElementNamed(tags, "span");
  const second = first && first.nextSibling;
  const [knob, state] = [bar, coffee].map(row => firstElementNamed(row, "span"));
  if (!badge || !second || !knob || !state) throw new Error("커피를 찾을 수 없습니다");
  badge.setAttribute("style", "top:0;left:8px");
  first.setAttribute("class", "tag");
  second.setAttribute("class", "tag two top");
  knob.setAttribute("style", "left:20%");
  state.setAttribute("style", "opacity:1");
  if (knob.getAttribute("style") !== "left:20%" || second.getAttribute("class") !== "tag two top") throw new Error("커피를 바꿀 수 없습니다");
}
