// 첫 버튼의 높이를 바꿔 글자, 옆 표식과 다음 행의 위치를 비교한다.
{
  const button = firstElementNamed(firstElementNamed(document.body, "div"), "button");
  if (button.id !== "first" || button.getAttribute("style") !== "height:60px") {
    throw new Error("첫 버튼의 높이 스타일이 다릅니다");
  }
  button.setAttribute("style", "height:84px");
  if (button.getAttribute("style") !== "height:84px") {
    throw new Error("첫 버튼의 높이를 변경할 수 없습니다");
  }
}
