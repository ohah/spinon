// 품절된 상품을 다시 판다. 카드 전체가 한꺼번에 또렷해지고 자리는 그대로여야 한다.
{
  const cup = firstElementNamed(document.body, "article");
  if (cup === null || cup.id !== "cup") throw new Error("머그컵을 찾을 수 없습니다");
  cup.setAttribute("style", "opacity:1");
  if (cup.getAttribute("style") !== "opacity:1") throw new Error("카드를 또렷하게 할 수 없습니다");
}
