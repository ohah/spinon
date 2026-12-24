// 두 번째 목록을 8번부터 센다. 글은 그대로이고 번호만 바뀐다.
{
  const steps = firstElementNamed(firstElementNamed(document.body, "section"), "ol");
  if (steps === null || steps.id !== "steps") throw new Error("목록을 찾을 수 없습니다");
  steps.setAttribute("start", "8");
  if (steps.getAttribute("start") !== "8") throw new Error("번호를 바꿀 수 없습니다");
}
