// 첫 소식을 접고 마지막 소식을 늘린다. 문서의 끝이 옮겨지고, 화면에 붙은 상자는 그대로 있어야 한다.
{
  const first = firstElementNamed(document.body, "article");
  const last = firstElementNamed(document.body, "section");
  if (!first || !last) throw new Error("소식을 찾을 수 없습니다");
  first.setAttribute("style", "height:24px;overflow:hidden");
  last.setAttribute("style", "height:120px");
  if (first.getAttribute("style") !== "height:24px;overflow:hidden" || last.getAttribute("style") !== "height:120px") throw new Error("소식을 바꿀 수 없습니다");
}
