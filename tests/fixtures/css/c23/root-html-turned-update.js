// 첫째 답을 접고 둘째 답을 펼친다. 화살표가 돌아간다. 도장을 반대로 기울이고 말풍선의 꼬리를 옮긴다.
// 오른쪽 그림을 위아래로 뒤집고 재생 표시를 아래로 돌린다. 막대의 줄무늬를 반대로 기울인다.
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
  const { stamp, first, second, tip, play, mirror, bar } = named;
  if (!stamp || !first || !second || !tip || !play || !mirror || !bar) throw new Error("질문을 찾을 수 없습니다");
  stamp.setAttribute("class", "stamp other");
  first.setAttribute("class", "");
  second.setAttribute("class", "open");
  tip.setAttribute("class", "tip end");
  play.setAttribute("class", "play down");
  mirror.setAttribute("class", "view fall");
  bar.setAttribute("class", "bar back");
  if (second.getAttribute("class") !== "open" || bar.getAttribute("class") !== "bar back") throw new Error("질문을 바꿀 수 없습니다");
}
