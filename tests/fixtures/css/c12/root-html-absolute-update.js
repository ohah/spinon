// 정렬 메뉴를 펼친다. 메뉴는 아래의 글을 밀지 않고 덮어야 한다.
{
  const sort = firstElementNamed(firstElementNamed(document.body, "nav"), "ul");
  if (sort === null || sort.id !== "sort") throw new Error("정렬 메뉴를 찾을 수 없습니다");
  sort.setAttribute("style", "display:block");
  if (sort.getAttribute("style") !== "display:block") throw new Error("정렬 메뉴를 펼칠 수 없습니다");
}
