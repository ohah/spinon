// 숨겨 둔 상자를 보이게 한다. 자리는 이미 비워 두었으므로 아무것도 움직이지 않는다.
{
  const hint = firstElementNamed(document.body, "section");
  if (hint === null || hint.id !== "hint") throw new Error("숨긴 상자를 찾을 수 없습니다");
  hint.setAttribute("style", "visibility:visible");
  if (hint.getAttribute("style") !== "visibility:visible") throw new Error("숨긴 상자를 바꿀 수 없습니다");
}
