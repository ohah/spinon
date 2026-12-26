// 제목과 할인율, 남은 수량의 그러데이션을 바꾼다. 끝난 행사의 글을 흐리게 하고, 고른 순서의 색을 정한다.
{
  const named = {};
  const collect = parent => {
    for (let node = parent.firstChild; node; node = node.nextSibling) {
      if (node.nodeType !== 1) continue;
      if (node.getAttribute("id")) named[node.getAttribute("id")] = node;
      collect(node);
    }
  };
  collect(document.body);
  const { title, sale, meter, now, second } = named;
  if (!title || !sale || !meter || !now || !second) throw new Error("행사를 찾을 수 없습니다");
  title.setAttribute("class", "shine cool");
  sale.setAttribute("class", "sale big");
  meter.setAttribute("class", "meter low");
  now.setAttribute("class", "now done");
  second.setAttribute("class", "picked");
  if (title.getAttribute("class") !== "shine cool" || second.getAttribute("class") !== "picked") throw new Error("행사를 바꿀 수 없습니다");
}
