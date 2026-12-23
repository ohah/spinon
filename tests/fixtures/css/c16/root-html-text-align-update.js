// 제목을 가운데로 옮긴다. 상자의 크기와 아래의 글자는 그대로다.
{
  const title = firstElementNamed(document.body, "div");
  if (title.id !== "title" || title.getAttribute("style") !== "height:24px;text-align:start") {
    throw new Error("제목의 스타일이 다릅니다");
  }
  title.setAttribute("style", "height:24px;text-align:center");
  if (title.getAttribute("style") !== "height:24px;text-align:center") {
    throw new Error("제목의 정렬을 변경할 수 없습니다");
  }
}
