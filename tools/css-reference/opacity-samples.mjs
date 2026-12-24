import { cell, stackingCards, step, styleSheet } from './stacking-samples.mjs';

export { cell, step, styleSheet };
const opacities = ['.5', '.25', '.8', '0', '1', '40%', '1.5', '-1'];
/** `html`과 `body`에 쓰는 불투명도. `[html의 스타일, body의 스타일]`이다. */
export const pages = [
  ['opacity:.5;background-color:#c9507a', ''], ['opacity:.5', 'background-color:#c9507a'], ['', 'opacity:.5;background-color:#c9507a'],
  ['background-color:#244878', 'opacity:.5;background-color:#c9507a'], ['opacity:0;background-color:#c9507a', 'background-color:#244878'],
  ['color-scheme:dark;opacity:.5', 'background-color:#c9507a'], ['opacity:.5;background-color:rgba(200,100,50,.5)', 'background-color:#90dbc7'],
  ['opacity:.5', 'opacity:.5;background-color:rgba(200,100,50,.5)'],
];
/** 만드는 방법이 다른 요소를 반투명한 묶음 안에 넣는다. */
function elementCards(image) {
  const back = '<nav style="height:26px"></nav>';
  const over = 'margin-top:-14px;';
  return [
    back + '<section style="' + over + 'opacity:.5"><img src="' + image + '" style="display:block"></section>',
    back + '<img src="' + image + '" style="display:block;' + over + 'opacity:.4">',
    back + '<section style="' + over + 'opacity:.5;border-radius:12px;overflow:hidden;border:3px solid #c9507a;height:40px"><article style="height:60px">XX XX</article></section>',
    back + '<section style="' + over + 'opacity:.6;margin-left:20px;width:60px;height:30px;box-shadow:0 0 0 6px #244878,4px 8px 0 4px #c9507a"></section>',
    back + '<section style="' + over + 'opacity:.6;margin-left:20px;width:60px;height:30px;background:rgb(255 233 168 / .5);border:4px solid rgb(201 80 122 / .5)">XX</section>',
    back + '<ul style="' + over + 'margin-left:0;padding-left:30px;list-style:disc;background:#ffe9a8;opacity:.5"><li>XX</li><li style="opacity:.5">X</li></ul>',
    back + '<section style="' + over + 'opacity:.5">XX <span style="background:#90dbc7;padding:0 4px;color:#c9507a;text-decoration:underline">XX</span></section>',
    back + '<section style="' + over + 'opacity:.5;visibility:hidden">XX<article style="visibility:visible;height:20px">X</article></section>',
    back + '<section style="' + over + 'opacity:.7"><article style="opacity:.7;height:40px"><div style="opacity:.7;height:30px;width:80px"><menu style="opacity:.7;height:20px;width:50px">XX</menu></div></article></section>',
    '<section style="opacity:.5;height:30px"><article style="position:absolute;margin:10px;width:60px;height:60px">XX</article></section>' + back,
    '<section style="opacity:.99;height:30px"><article style="position:relative;z-index:9;height:40px">XX</article></section><nav style="position:relative;height:20px"></nav>',
    '<div style="display:flex">' + '<section style="width:50px;height:40px;opacity:.5;order:1;margin-left:-20px">XX</section><article style="width:50px;height:40px">XX</article></div>',
    back + '<section style="' + over + 'height:20px;opacity:0">XX</section>',
  ];
}
// Chrome은 자르는 상자의 테두리 위에서 잘려 나간 자식에게 입력을 준다. 이 동작은 따르지 않으므로 그런 문서는 뺀다.
const hasClippingBorder = html => /overflow:hidden;[^"]*border:/.test(html);
export const opacityCards = image => [...stackingCards({ count: 240, seed: 20271231, opacities }).filter(html => !hasClippingBorder(html)), ...elementCards(image)];
