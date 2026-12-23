// 화살표가 위를 가리키다가 아래를 가리킨다. 다른 상자의 자리는 그대로다.
{
  const arrow = firstElementNamed(document.body, "nav");
  const style = "border-color:#c9507a transparent transparent";
  if (arrow === null || arrow.id !== "arrow") throw new Error("화살표를 찾을 수 없습니다");
  arrow.setAttribute("style", style);
  if (arrow.getAttribute("style") !== style) throw new Error("화살표를 뒤집을 수 없습니다");
}
