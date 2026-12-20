// 기본 앱의 루트 스크립트 끝에 붙여 실행한다. 두 축을 바꾼 뒤 한 축을 지운다.
{
  const row = firstElementNamed(document.body, "div");
  const picture = firstElementNamed(row, "img");
  if (!picture || picture.getAttribute("width") !== "72" ||
      picture.hasAttribute("height") || picture.hasAttribute("style")) {
    throw new Error("이미지의 초기 너비 또는 높이가 다릅니다");
  }
  picture.setAttribute("height", "30");
  picture.setAttribute("width", "108");
  if (picture.getAttribute("height") !== "30") {
    throw new Error("이미지 높이 변경이 반영되지 않았습니다");
  }
  picture.removeAttribute("height");
  if (picture.hasAttribute("height") || picture.getAttribute("width") !== "108" ||
      picture.hasAttribute("style")) {
    throw new Error("이미지 크기 속성과 인라인 스타일이 분리되지 않았습니다");
  }
}
