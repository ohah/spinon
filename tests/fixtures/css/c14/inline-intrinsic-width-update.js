// 버튼 자체는 그대로 두고 한 구간의 글자 크기만 바꾼다.
{
  const button = firstElementNamed(firstElementNamed(document.body, "div"), "button");
  const accent = firstElementNamed(button, "span");
  if (button.id !== "first" || !accent || accent.getAttribute("style") !== "font-size:12px") {
    throw new Error("글자 크기 변경 전의 문서가 다릅니다");
  }
  accent.setAttribute("style", "font-size:20px");
  if (accent.getAttribute("style") !== "font-size:20px") {
    throw new Error("인라인 글자의 크기를 변경할 수 없습니다");
  }
}
