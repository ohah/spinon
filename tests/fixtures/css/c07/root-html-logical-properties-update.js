// 글의 방향을 바꾼다. 시작하는 쪽과 끝나는 쪽에 쓴 여백과 테두리가 좌우로 뒤집혀야 한다.
{
  const talk = firstElementNamed(document.body, "section");
  if (talk === null || talk.id !== "talk") throw new Error("대화를 찾을 수 없습니다");
  talk.setAttribute("dir", "rtl");
  if (talk.getAttribute("dir") !== "rtl") throw new Error("글의 방향을 바꿀 수 없습니다");
}
