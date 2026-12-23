// 긴 주소를 상자의 너비에서 나눈다. 상자의 크기와 아래의 글자는 그대로다.
{
  const title = firstElementNamed(document.body, "div");
  if (title.id !== "title" || title.getAttribute("style") !== "width:144px;height:72px;overflow-wrap:normal") {
    throw new Error("주소의 스타일이 다릅니다");
  }
  title.setAttribute("style", "width:144px;height:72px;overflow-wrap:anywhere");
  if (title.getAttribute("style") !== "width:144px;height:72px;overflow-wrap:anywhere") {
    throw new Error("주소의 줄바꿈을 변경할 수 없습니다");
  }
}
