// 원본과 너비를 유지한 채 첫 그림의 높이 제한을 바꾼다.
{
  const image = firstElementNamed(firstElementNamed(document.body, "div"), "img");
  if (image.getAttribute("id") !== "first" ||
      image.getAttribute("style") !== "width:72px;aspect-ratio:2;max-height:36px") {
    throw new Error("첫 그림의 높이 상한을 확인할 수 없습니다");
  }
  image.setAttribute("style", "width:72px;aspect-ratio:2;min-height:60px");
  if (image.getAttribute("style") !== "width:72px;aspect-ratio:2;min-height:60px") {
    throw new Error("이미지의 최소 높이가 반영되지 않았습니다");
  }
}
