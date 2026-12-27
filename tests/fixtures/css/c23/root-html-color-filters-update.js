// 색을 바꾸고 마지막 견본은 반대 방향으로 색상을 돌린다.
document.body.setAttribute("class", "swap");
if (document.body.getAttribute("class") !== "swap") throw new Error("색 견본을 바꿀 수 없습니다");
