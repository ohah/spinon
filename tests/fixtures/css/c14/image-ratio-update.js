// 원본과 너비를 유지한 채 첫 그림만 정사각형으로 바꾼다.
{
  const image = firstElementNamed(firstElementNamed(document.body, "div"), "img");
  if (image.getAttribute("id") !== "first" ||
      image.getAttribute("style") !== "aspect-ratio:auto 2 / 1") {
    throw new Error("첫 그림의 자동 비율을 확인할 수 없습니다");
  }
  image.setAttribute("style", "aspect-ratio:1 / 1");
  if (image.getAttribute("style") !== "aspect-ratio:1 / 1") {
    throw new Error("이미지의 정사각형 비율이 반영되지 않았습니다");
  }
}
