import { generator } from './flex-tree-samples.mjs';

export const cell = [160, 120];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
/** 이름의 첫 글자로 입력을 받는 요소를 구별한다. 요소마다 색이 다르다. */
const tags = { section: '#ffe9a8', article: '#90dbc7', header: '#d5dde5', footer: '#c9507a', nav: '#244878', div: '#f4b183', menu: '#a9d18e', blockquote: '#b4a7d6' };
/** 두 화면에서 함께 쓰는 스타일 */
export const styleSheet = 'body{margin:0;font-family:Ahem;font-size:10px;line-height:10px;color:#142a46}menu,blockquote{margin:0;padding:0;list-style:none}'
  + Object.entries(tags).map(([tag, color]) => tag + '{background-color:' + color + '}').join('');

/** 목록과 이미지, 버튼, 가로줄처럼 만드는 방법이 다른 요소의 층 */
export function elementCards(image) {
  const mark = '<nav style="height:30px;margin-top:-12px"></nav>';
  const shift = 'position:relative;top:6px;left:9px;';
  return [
    '<ul style="margin:0;padding-left:30px;list-style:disc"><li style="' + shift + 'background:#ffe9a8">XX</li><li style="background:#90dbc7;margin-top:-6px">X</li></ul>' + mark,
    '<ul style="' + shift + 'margin:0;padding-left:30px;list-style:square;background:#ffe9a8"><li>XX</li></ul>' + mark,
    '<section><img src="' + image + '" style="display:block;' + shift + '"></section>' + mark,
    '<section style="' + shift + 'z-index:-1"><img src="' + image + '" style="display:block;position:relative;top:-4px;left:50px"></section><article style="height:24px;width:70px;margin-top:-20px">XX</article>',
    '<div style="display:flex;align-items:flex-start;overflow:hidden;border-radius:12px;height:50px"><img src="' + image + '" style="z-index:1"><section style="width:60px;height:36px;margin-left:-20px;' + shift + 'z-index:0">XX</section></div>',
    '<div style="display:flex"><button style="' + shift + 'font:10px/10px Ahem;color:#142a46;background:#ffe9a8;border:2px solid #c9507a;padding:4px 8px;border-radius:0">XX</button></div>' + mark,
    '<section style="height:10px"></section><hr style="' + shift + 'margin:0;border:0;height:20px;width:80px;background:#c9507a">' + mark,
    '<section style="' + shift + '">X<span style="background:#90dbc7;padding:0 3px">XX</span>X</section>' + mark,
    '<section style="visibility:hidden;height:40px;' + shift + 'z-index:2">XX<article style="visibility:visible;width:40px;height:16px;' + shift + 'z-index:-1">X</article></section>' + mark,
    '<section style="display:none;position:relative;z-index:9">XX</section><article style="height:30px;' + shift + '">X</article>' + mark,
    '<section style="' + shift + 'z-index:2147483647;height:20px"></section><article style="' + shift + 'z-index:2147483646;height:20px;margin-top:-10px"></article>',
    // 넘친 글자는 오른쪽 끝을 픽셀에 맞춘 자리까지만 입력을 받는다.
    '<section style="margin-left:10.3px;width:5px">XX</section><section style="margin-left:14.4px;width:5px">XX</section>',
    '<section style="margin-left:37.6px;width:5px;direction:rtl">XX</section><section style="margin-left:33.7px;width:5px;direction:rtl">XX</section>',
    '<section style="' + shift + 'box-shadow:0 0 0 6px #244878;height:20px;width:80px"></section><article style="height:20px"></article>',
  ];
}

/** 서로 겹치는 상자에 `position:relative`와 `z-index`를 섞는다. `opacities`를 주면 불투명도도 섞는다. */
export function stackingCards({ count = 260, seed = 20271226, positions = ['relative'], opacities = [] } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const px = (low, high) => low + Math.floor(next() * (high - low + 1)) + 'px';
  const inset = () => pick([px(-24, 30), px(-24, 30), px(-24, 30), '10%', '-14%', 'calc(20% - 6px)', 'auto']);
  const card = () => {
    const names = Object.keys(tags).sort(() => next() - 0.5);
    const box = (depth, isItem) => {
      if (!names.length) return '';
      const tag = names.pop();
      const isPositioned = next() < 0.5;
      const style = [
        next() < 0.7 && 'width:' + pick([px(18, 70), px(18, 70), '60%']), next() < 0.7 && 'height:' + px(10, 44),
        next() < 0.5 && 'margin:' + px(-16, 8) + ' ' + px(-6, 6) + ' ' + px(-16, 8) + ' ' + px(-6, 20),
        isPositioned && 'position:' + pick(positions),
        isPositioned && next() < 0.75 && pick(['top', 'top', 'bottom']) + ':' + inset(),
        isPositioned && next() < 0.75 && pick(['left', 'left', 'right']) + ':' + inset(),
        isPositioned && next() < 0.15 && 'left:' + px(-10, 20) + ';right:' + px(-10, 20),
        (isPositioned || isItem || next() < 0.1) && next() < 0.6 && 'z-index:' + pick(['-2', '-1', '-1', '0', '1', '1', '2', 'auto']),
        opacities.length && next() < 0.4 && 'opacity:' + pick(opacities),
        next() < 0.12 && 'overflow:hidden', next() < 0.1 && 'padding:4px', next() < 0.1 && 'border:2px solid #142a46',
        isItem && next() < 0.2 && 'order:' + pick(['-1', '1']), isItem && 'flex:none',
      ];
      const display = depth < 2 && next() < 0.3 ? pick(['flex', 'flex', 'grid']) : 'block';
      if (display !== 'block') style.push('display:' + display, 'align-items:flex-start');
      if (next() < 0.1) style.push('direction:rtl');
      const children = depth < 3 ? Array.from({ length: Math.floor(next() * 3.4) }, () => (next() < 0.25 ? 'X' : '') + box(depth + 1, display !== 'block')).join('') : '';
      return '<' + tag + ' style="' + style.filter(Boolean).join(';') + '">' + children + (next() < 0.5 ? 'XX' : '') + '</' + tag + '>';
    };
    return box(0, false) + box(0, false);
  };
  return Array.from({ length: count }, card);
}
