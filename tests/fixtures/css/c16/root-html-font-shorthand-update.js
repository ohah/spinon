// 안내문의 글꼴과 배경, 대소문자를 한꺼번에 바꾼다. 줄임 속성에서 쓰지 않은 값은 초기값으로 돌아간다.
{
  const notice = firstElementNamed(document.body, "article");
  if (notice === null || notice.id !== "notice") throw new Error("안내문을 찾을 수 없습니다");
  notice.setAttribute("style", "font:bold 18px/1.6 sans-serif;background:#ffe9a8;text-transform:capitalize");
  if (!notice.getAttribute("style").startsWith("font:bold")) throw new Error("안내문의 모양을 바꿀 수 없습니다");
}
