// 같은 문서에서 첫 버튼의 줄바꿈과 주변 상자 위치가 함께 바뀌는지 확인한다.
{
  const button = firstElementNamed(firstElementNamed(document.body, "div"), "button");
  if (button.id !== "first" || button.getAttribute("style") !== "width:min-content") {
    throw new Error("첫 버튼의 크기 스타일이 다릅니다");
  }
  button.setAttribute("style", "width:max-content");
  if (button.getAttribute("style") !== "width:max-content") {
    throw new Error("첫 버튼의 너비를 변경할 수 없습니다");
  }
}
