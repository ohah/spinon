// 다섯째 줄의 자동 보간 그림 한 개만 옮겨 반대편 가장자리를 자른다.
{
  let row = firstElementNamed(document.body, "div");
  for (let index = 0; index < 4; ++index) {
    do {
      row = row.nextSibling;
    } while (row && row.nodeType !== 1);
  }
  const photo = firstElementNamed(row, "img").nextSibling.nextSibling;
  const style = photo.getAttribute("style");
  if (photo.localName !== "img" ||
      style !== "width:80px;height:56px;object-fit:cover;object-position:right 8px bottom 8px;image-rendering:auto") {
    throw new Error("이동할 그림의 원래 위치를 확인할 수 없습니다");
  }
  const moved = style.replace("right 8px bottom 8px", "left 8px top 8px");
  photo.setAttribute("style", moved);
  if (photo.getAttribute("style") !== moved) {
    throw new Error("그림 위치 변경이 반영되지 않았습니다");
  }
}
