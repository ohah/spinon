// 장소에 그은 밑줄을 굵게 하고 색을 바꾼다. 글자의 자리는 그대로다.
{
  const paragraphs = [];
  for (let child = document.body.firstChild; child !== null; child = child.nextSibling) {
    if (child.nodeType === 1 && child.localName === "p") paragraphs.push(child);
  }
  const note = firstElementNamed(paragraphs[2], "u");
  if (note === null || note.id !== "note") throw new Error("밑줄 그은 글을 찾을 수 없습니다");
  const style = "text-decoration:underline 5px #c9507a";
  note.setAttribute("style", style);
  if (note.getAttribute("style") !== style) throw new Error("밑줄을 변경할 수 없습니다");
}
