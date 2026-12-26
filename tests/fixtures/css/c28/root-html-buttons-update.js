// 한 잔만 남아 빼기를 잠그고, 밤 배달을 켜서 버튼을 잠근다. 결제 버튼은 테두리와 배경을 정해 꾸민다.
{
  const orders = firstElementNamed(document.body, "article");
  let night = orders && orders.nextSibling;
  while (night && night.localName !== "article") night = night.nextSibling;
  const [less, on] = [orders, night].map(card => firstElementNamed(firstElementNamed(card, "p"), "button"));
  const pay = firstElementNamed(document.body, "button");
  if (!less || !on || !pay) throw new Error("버튼을 찾을 수 없습니다");
  less.setAttribute("disabled", "");
  on.setAttribute("disabled", "");
  pay.setAttribute("class", "pay done");
  if (pay.getAttribute("class") !== "pay done") throw new Error("버튼을 바꿀 수 없습니다");
}
