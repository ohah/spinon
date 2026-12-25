// 세 번째 단계를 끝낸다. 표시가 채워지고 글 뒤에 꼬리표가 생겨야 한다. 금액의 이름은 속성에서 읽으므로 속성을 바꾸면 따라 바뀐다.
{
  const list = firstElementNamed(document.body, "section");
  let step = list && firstElementNamed(list, "p");
  while (step && (step.localName !== "p" || step.getAttribute("class") === "done")) step = step.nextSibling;
  if (!step) throw new Error("배송 단계를 찾을 수 없습니다");
  step.setAttribute("class", "done");
  const price = firstElementNamed(firstElementNamed(document.body, "article"), "b");
  if (!price || price.getAttribute("data-label") !== "합계") throw new Error("금액을 찾을 수 없습니다");
  price.setAttribute("data-label", "결제한 금액");
}
