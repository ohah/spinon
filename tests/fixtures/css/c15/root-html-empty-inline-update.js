// 첫 구간을 나타내는 선과 도착한 몫의 막대를 늘인다. 마지막 도시가 다음 줄로 넘어가고 아래의 카드가 내려가야 한다.
{
  const route = firstElementNamed(document.body, "article");
  const cities = route && firstElementNamed(route, "p");
  const leg = cities && firstElementNamed(cities, "span");
  let progress = route && route.nextSibling;
  while (progress && progress.id !== "progress") progress = progress.nextSibling;
  const bar = progress && firstElementNamed(progress, "p");
  const done = bar && firstElementNamed(bar, "span");
  if (!leg || leg.id !== "leg" || !done || done.id !== "done") throw new Error("늘일 요소를 찾을 수 없습니다");
  leg.setAttribute("style", "padding:0 78px");
  done.setAttribute("style", "padding:0 75px");
  if (done.getAttribute("style") !== "padding:0 75px") throw new Error("막대를 늘일 수 없습니다");
}
