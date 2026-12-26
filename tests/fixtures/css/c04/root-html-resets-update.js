// 새 소식을 켜고 문자 메시지의 잠금을 푼다. 도움말의 색은 유틸리티 층의 규칙이 이긴다.
{
  const list = firstElementNamed(document.body, "ul");
  const next = item => {
    let node = item.nextSibling;
    while (node && node.localName !== "li") node = node.nextSibling;
    return node;
  };
  const news = next(firstElementNamed(list, "li"));
  const message = next(news);
  const tip = firstElementNamed(document.body, "p");
  firstElementNamed(news, "button").setAttribute("class", "on");
  message.setAttribute("class", "");
  tip.setAttribute("class", "tip quiet");
  if (tip.getAttribute("class") !== "tip quiet") throw new Error("도움말을 바꿀 수 없습니다");
}
