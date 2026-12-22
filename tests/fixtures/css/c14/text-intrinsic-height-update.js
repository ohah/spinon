// 높이 키워드를 유지하고 너비만 바꿔 줄 수와 다음 행의 위치를 비교한다.
{
  const button = firstElementNamed(firstElementNamed(document.body, "div"), "button");
  if (button.id !== "first" || button.getAttribute("style") !== "width:min-content;height:max-content") {
    throw new Error("첫 버튼의 크기 스타일이 다릅니다");
  }
  button.setAttribute("style", "width:max-content;height:max-content");
  if (button.getAttribute("style") !== "width:max-content;height:max-content") {
    throw new Error("첫 버튼의 너비를 변경할 수 없습니다");
  }
}
