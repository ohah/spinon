// 날짜는 줄을 나눌 수 있게 하고, 잘리던 번호는 글자 사이에서 나눠 모두 보이게 한다. 첫 상자의 글은 앞줄부터 차고 마지막 상자는 한 줄만큼 높아져야 한다.
{
  const cards = [];
  for (let node = firstElementNamed(document.body, "article"); node; node = node.nextSibling) {
    if (node.localName === "article") cards.push(node);
  }
  const day = firstElementNamed(firstElementNamed(cards[0], "p"), "span");
  if (!day || day.getAttribute("class") !== "day") throw new Error("날짜를 찾을 수 없습니다");
  day.setAttribute("class", "day loose");
  const link = firstElementNamed(firstElementNamed(cards[4], "p"), "span");
  if (!link || link.getAttribute("class") !== "link") throw new Error("확인 번호를 찾을 수 없습니다");
  link.setAttribute("class", "link open");
  if (day.getAttribute("class") !== "day loose" || link.getAttribute("class") !== "link open") throw new Error("줄바꿈을 바꿀 수 없습니다");
}
