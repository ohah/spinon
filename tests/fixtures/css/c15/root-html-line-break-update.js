// 주소의 층과 이름 사이에 줄바꿈을 넣는다. 뒤의 공백은 사라지고 아래의 상자가 한 줄만큼 내려간다.
{
  const address = firstElementNamed(document.body, "address");
  const floor = address === null ? null : firstElementNamed(address, "span");
  if (floor === null || floor.id !== "floor") throw new Error("주소의 층을 찾을 수 없습니다");
  const lineBreak = document.createElement("br");
  floor.appendChild(lineBreak);
  if (firstElementNamed(floor, "br") !== lineBreak || address.textContent !== "강원특별자치도 춘천시스포츠타운길 3992층 안내소") {
    throw new Error("줄바꿈을 넣을 수 없습니다");
  }
}
