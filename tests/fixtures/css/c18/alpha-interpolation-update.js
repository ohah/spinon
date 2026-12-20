// 넷째 줄의 자동 보간 그림에서 투명한 픽셀의 RGB만 교체한다.
{
  let row = firstElementNamed(document.body, "div");
  for (let index = 0; index < 3; ++index) {
    do {
      row = row.nextSibling;
    } while (row && row.nodeType !== 1);
  }
  const photo = firstElementNamed(row, "img").nextSibling.nextSibling;
  const source = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAYAAADED76LAAAALUlEQVR4nGP4z/Cf4f9OiwbFsxv+f47P+Y/OxysJ4jPgkwTxGfBJgvgMg8ANAMIonIHixkoqAAAAAElFTkSuQmCC";
  if (photo.localName !== "img" || !photo.getAttribute("style").includes("image-rendering:auto") ||
      photo.getAttribute("src") === source) {
    throw new Error("교체할 반투명 원본을 확인할 수 없습니다");
  }
  photo.setAttribute("src", source);
  if (photo.getAttribute("src") !== source) {
    throw new Error("투명 픽셀 색상 변경이 반영되지 않았습니다");
  }
}
