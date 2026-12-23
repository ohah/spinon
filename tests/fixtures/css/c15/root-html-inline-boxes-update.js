// 강조한 글의 안쪽 여백을 넓힌다. 글자가 밀려나 줄을 나누는 자리가 바뀐다.
{
  const paragraphs = [];
  for (let child = document.body.firstChild; child !== null; child = child.nextSibling) {
    if (child.nodeType === 1 && child.localName === "p") paragraphs.push(child);
  }
  const note = firstElementNamed(paragraphs[2], "span");
  if (note === null || note.id !== "note") throw new Error("강조한 글을 찾을 수 없습니다");
  note.setAttribute("style", "padding:0 24px");
  if (note.getAttribute("style") !== "padding:0 24px") throw new Error("여백을 변경할 수 없습니다");
}
