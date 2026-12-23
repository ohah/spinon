// 제목의 글자 사이를 4px씩 넓힌다. 상자의 크기와 아래의 글자는 그대로다.
{
  const title = firstElementNamed(document.body, "div");
  if (title.id !== "title" || title.getAttribute("style") !== "height:24px;letter-spacing:0") {
    throw new Error("제목의 스타일이 다릅니다");
  }
  title.setAttribute("style", "height:24px;letter-spacing:4px");
  if (title.getAttribute("style") !== "height:24px;letter-spacing:4px") {
    throw new Error("제목의 글자 간격을 변경할 수 없습니다");
  }
}
