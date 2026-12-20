// 처음 행의 첫 열과 이미지 속성을 함께 바꿔 Grid 영역을 다시 계산한다.
{
  const row = firstElementNamed(document.body, "div");
  const grid = firstElementNamed(row, "div");
  const photo = firstElementNamed(grid, "img");
  if (!photo || grid.hasAttribute("style") || photo.getAttribute("width") !== "50%") {
    throw new Error("초기 이미지의 열 또는 너비가 다릅니다");
  }
  grid.setAttribute("style", "grid-template-columns:144px 80px 64px");
  photo.setAttribute("width", "75%");
  if (photo.hasAttribute("style") || photo.getAttribute("width") !== "75%" ||
      grid.getAttribute("style") !== "grid-template-columns:144px 80px 64px") {
    throw new Error("이미지 너비 또는 Grid 열 변경이 누락됐습니다");
  }
}
