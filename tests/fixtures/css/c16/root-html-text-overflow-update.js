// 목록을 좁힌다. 긴 제목이 더 줄어들고, 마지막 제목도 줄면서 뒤의 표시가 숨어야 한다. 짧은 제목은 그대로여야 한다.
{
  const list = firstElementNamed(document.body, "article");
  if (!list || list.id !== "list") throw new Error("재생 목록을 찾을 수 없습니다");
  list.setAttribute("style", "width:236px");
  if (list.getAttribute("style") !== "width:236px") throw new Error("목록을 좁힐 수 없습니다");
}
