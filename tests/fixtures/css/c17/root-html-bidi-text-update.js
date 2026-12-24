// 안내판의 글을 오른쪽에서 왼쪽으로 놓는다. 줄마다 막대는 오른쪽 끝으로, 글 뒤의 점은 글의 왼쪽으로 가야 한다.
{
  const board = firstElementNamed(document.body, "article");
  if (!board || board.id !== "board") throw new Error("안내판을 찾을 수 없습니다");
  board.setAttribute("dir", "rtl");
  if (board.getAttribute("dir") !== "rtl") throw new Error("글의 방향을 바꿀 수 없습니다");
}
