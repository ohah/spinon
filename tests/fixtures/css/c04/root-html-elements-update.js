// 숨겨 둔 알림을 보이고 모임 이름을 숨긴다. 사이에 있는 요소는 알림의 높이만큼 내려간다.
{
  const notice = firstElementNamed(document.body, "aside");
  const address = firstElementNamed(document.body, "address");
  if (notice.getAttribute("hidden") !== "" || address.getAttribute("hidden") !== null) {
    throw new Error("숨긴 요소가 다릅니다");
  }
  notice.removeAttribute("hidden");
  address.setAttribute("hidden", "");
  if (notice.getAttribute("hidden") !== null || address.getAttribute("hidden") !== "") {
    throw new Error("hidden 속성을 변경할 수 없습니다");
  }
}
