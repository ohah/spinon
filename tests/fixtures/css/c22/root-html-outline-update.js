// 고른 요금제를 바꾼다. 선은 자리를 차지하지 않으므로 상자는 움직이지 않아야 한다.
{
  const outlines = [["article", "outline:1px solid #b8c4d2"], ["section", "outline:3px solid #244878;outline-offset:3px"]];
  for (const [name, style] of outlines) {
    const plan = firstElementNamed(document.body, name);
    if (!plan) throw new Error("요금제를 찾을 수 없습니다");
    plan.setAttribute("style", style);
    if (plan.getAttribute("style") !== style) throw new Error("요금제의 선을 바꿀 수 없습니다");
  }
}
