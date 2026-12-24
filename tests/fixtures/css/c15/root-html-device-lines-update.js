// 본문을 크게 바꾼다. 글줄은 바뀐 크기에서도 기기의 픽셀에 맞아야 한다.
{
  const guide = firstElementNamed(document.body, "article");
  if (guide === null || guide.id !== "guide") throw new Error("본문을 찾을 수 없습니다");
  guide.setAttribute("style", "font-size:18px;line-height:1.7");
  if (guide.getAttribute("style") !== "font-size:18px;line-height:1.7") throw new Error("본문의 글자 크기를 바꿀 수 없습니다");
}
