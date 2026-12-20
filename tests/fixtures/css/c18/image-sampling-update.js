// 같은 원본을 공유하는 첫 줄에서 상속을 받는 그림만 바꾼다.
{
  const row = firstElementNamed(document.body, "div");
  if (!row || row.id !== "start" || row.getAttribute("style") !== "image-rendering:auto") {
    throw new Error("첫 줄의 초기 샘플링을 확인할 수 없습니다");
  }
  row.setAttribute("style", "image-rendering:pixelated");
  if (row.getAttribute("style") !== "image-rendering:pixelated") {
    throw new Error("샘플링 변경이 누락됐습니다");
  }
}
