// 첫 소식을 펼친다. 줄 수를 정하지 않으면 네 줄이 모두 보이고 아래의 소식은 그만큼 내려가야 한다. 안내 상자는 보통 블록으로 바꾼다.
{
  const story = firstElementNamed(document.body, "article");
  const text = story && firstElementNamed(story, "p");
  if (!text || text.getAttribute("class") !== "text") throw new Error("첫 소식을 찾을 수 없습니다");
  text.setAttribute("class", "text open");
  const note = firstElementNamed(document.body, "section");
  if (!note || note.getAttribute("class") !== "note") throw new Error("안내 상자를 찾을 수 없습니다");
  note.setAttribute("class", "note plain");
  if (text.getAttribute("class") !== "text open" || note.getAttribute("class") !== "note plain") throw new Error("소식을 펼칠 수 없습니다");
}
