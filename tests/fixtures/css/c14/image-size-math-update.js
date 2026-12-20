// 첫 그림의 너비를 부모 너비의 40% - 24px에서 60% - 24px로 바꾼다.
{
  const image = firstElementNamed(firstElementNamed(document.body, "div"), "img");
  if (image.getAttribute("id") !== "first" ||
      image.getAttribute("style") !== "width:calc(40% - 24px);aspect-ratio:2") {
    throw new Error("첫 그림의 너비를 확인할 수 없습니다");
  }
  image.setAttribute("style", "width:calc(60% - 24px);aspect-ratio:2");
  if (image.getAttribute("style") !== "width:calc(60% - 24px);aspect-ratio:2") {
    throw new Error("이미지의 너비가 반영되지 않았습니다");
  }
}
