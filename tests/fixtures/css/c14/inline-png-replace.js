// 첫 이미지만 4 × 2px 녹색 PNG로 교체한다. 나머지 이미지는 기존 주소를 유지한다.
{
  const row = firstElementNamed(document.body, "div");
  const grid = firstElementNamed(row, "div");
  const photo = firstElementNamed(grid, "img");
  const source = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAQAAAACCAYAAAB/qH1jAAAAEklEQVR4nGNQuBPwHxkzoAsAAC/FElm/zDOUAAAAAElFTkSuQmCC";
  if (!photo || photo.getAttribute("width") !== "50%" || photo.getAttribute("src") === source) {
    throw new Error("교체할 첫 이미지가 예상과 다릅니다");
  }
  photo.setAttribute("src", source);
  if (photo.getAttribute("src") !== source) {
    throw new Error("첫 이미지의 주소를 변경하지 못했습니다");
  }
}
