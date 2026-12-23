// 페이지를 밝은 화면으로 바꾼다. 색을 정하지 않은 글자와 테두리도 함께 바뀐다.
{
  const page = document.documentElement;
  const style = "color-scheme:light";
  if (page.getAttribute("style") !== "color-scheme:dark") throw new Error("어두운 화면이 아닙니다");
  page.setAttribute("style", style);
  if (page.getAttribute("style") !== style) throw new Error("화면을 바꿀 수 없습니다");
}
