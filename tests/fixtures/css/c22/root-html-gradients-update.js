// 저녁이 되어 사용량이 늘었다. 배경의 그림만 바뀌므로 상자는 움직이지 않아야 한다.
{
  const inBody = name => firstElementNamed(document.body, name);
  const backgrounds = [
    [document.body, "background:linear-gradient(#f4b183, #edf2f7 420px)"],
    [inBody("section"), "background:linear-gradient(90deg, #c9507a 75%, #ffffff 75%)"],
    [firstElementNamed(inBody("figure"), "i"), "background:radial-gradient(closest-side, #edf2f7 62%, transparent 64%), conic-gradient(#c9507a 75%, #90dbc7 0 90%, #ffffff 0)"],
  ];
  for (const [item, style] of backgrounds) {
    if (!item) throw new Error("사용량을 찾을 수 없습니다");
    item.setAttribute("style", style);
    if (item.getAttribute("style") !== style) throw new Error("배경을 바꿀 수 없습니다");
  }
}
