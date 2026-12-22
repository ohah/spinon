// 첫 상자를 Flex로 바꿔, 넘친 자식이 다음 상자의 아래에서 위로 올라오게 한다.
{
  const tile = firstElementNamed(firstElementNamed(document.body, "div"), "div");
  const box = firstElementNamed(tile, "div");
  if (box.id !== "first" || box.getAttribute("style") !== "display:block") {
    throw new Error("첫 상자의 스타일이 다릅니다");
  }
  box.setAttribute("style", "display:flex");
  if (box.getAttribute("style") !== "display:flex") {
    throw new Error("첫 상자의 스타일을 변경할 수 없습니다");
  }
}
