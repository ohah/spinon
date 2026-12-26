// 숫자를 글 아래로 내리고 둘째 갈래를 고른다. 형광펜을 밑줄로 바꾸고 점을 이름 앞으로 옮긴다.
// 첫 풀이를 닫고 둘째 풀이를 연다.
{
  const heading = firstElementNamed(document.body, "h1");
  const bell = firstElementNamed(heading, "span");
  const count = firstElementNamed(bell, "b");
  const article = firstElementNamed(document.body, "article");
  const rows = [];
  for (let node = firstElementNamed(article, "p"); node; node = node.nextSibling) {
    if (node.localName === "p") rows.push(node);
  }
  const [tabs, person, order, notes] = rows;
  const all = firstElementNamed(tabs, "span");
  const next = all && all.nextSibling;
  const dot = firstElementNamed(firstElementNamed(person, "span"), "b");
  const mark = firstElementNamed(order, "span");
  const cold = firstElementNamed(notes, "span");
  let week = cold && cold.nextSibling;
  while (week && week.localName !== "span") week = week.nextSibling;
  if (!count || !next || !dot || !mark || !week) throw new Error("소식을 찾을 수 없습니다");
  count.setAttribute("style", "top:auto;bottom:-4px");
  all.setAttribute("class", "tab");
  next.setAttribute("class", "tab on");
  dot.setAttribute("style", "right:auto;left:-12px;background-color:#c9507a");
  mark.setAttribute("class", "mark thin");
  firstElementNamed(cold, "b").setAttribute("class", "tip off");
  firstElementNamed(week, "b").setAttribute("class", "tip end");
  if (next.getAttribute("class") !== "tab on" || mark.getAttribute("class") !== "mark thin") throw new Error("소식을 바꿀 수 없습니다");
}
