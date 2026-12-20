// 첫 그림만 옮긴다. 뒤의 잘못된 선언은 앞에서 지정한 위치를 덮어쓰지 않는다.
{
  const row = firstElementNamed(document.body, "div");
  const photo = firstElementNamed(row, "img");
  if (!photo || photo.id !== "start" || photo.hasAttribute("style")) {
    throw new Error("첫 그림의 초기 위치를 확인할 수 없습니다");
  }
  const position = "object-position:calc(25% - 6px) top;object-position:right 12px bottom";
  photo.setAttribute("style", position);
  if (photo.getAttribute("style") !== position) {
    throw new Error("첫 그림의 위치 변경이 누락됐습니다");
  }
}
