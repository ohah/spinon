import { read } from './flex-grid-width-checks.mjs';
import { verifyReference } from './intrinsic-width-browser.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const image = style => '<img alt="" src="' + png + '" style="display:block;' + style + '">';
const words = '<div>HHH HH</div>';
const contents = {
  blocks: words + '<div>HH</div>',
  mixed: 'HHH HH<div>HH HHH HH</div>H',
  margins: '<p style="margin:12px 6px">HHH HH</p><p style="margin:20px 2px">HH</p>',
  percent: '<div style="width:50%">HHH HH HH</div><div>HHHH</div>',
  imageMax: image('width:200px;max-width:100%') + words,
  nested: '<div style="padding:3px 5px;border:1px solid #244878"><div>HHH HH</div>HH</div>',
  limits: '<div style="min-width:70px">H</div><div style="max-width:40px">HHH HH</div>',
  keyword: '<div style="width:max-content">HHH HH HH</div>H',
  inline: '<div>H<span>HH</span> <span style="font-size:12px">HH</span></div>HH HHH',
  hidden: '<div style="display:none">HHHHHHHH</div><div>HH H</div>',
  blank: '   ',
  box: '<div style="height:20px"></div><div>H</div>',
  calc: '<div style="width:calc(50% + 10px)">HHH HH</div><div>HHHH H</div>',
  button: '<button style="display:block;padding:2px;border:1px solid #244878;font:inherit;color:#142a46">HHH HH</button><div>H</div>',
  flex: '<div style="display:flex;gap:4px"><div>HHH HH</div><div>HH</div></div>',
  flexColumn: '<div style="display:flex;flex-direction:column"><div>HHH HH</div><div>HH</div></div>H',
  flexWrap: '<div style="display:flex;flex-wrap:wrap"><div>HHH</div><div>HH</div><div>HHH</div></div>',
  grid: '<div style="display:flex"><div style="display:grid;grid-template-rows:auto;grid-template-columns:auto auto;column-gap:4px"><div>HH H</div><div>HHH HH</div></div></div>',
  image: image('') + '<div>HH</div>',
  imageWidth: image('width:100%') + words,
  imageCalc: image('max-width:calc(100% - 6px)') + words,
  imageNested: '<div style="margin:2px 5px">' + image('max-width:80%') + '</div><div>HH HH</div>',
  imageFlex: '<div style="display:flex;gap:4px">' + image('width:40px') + '<div>HH H</div></div>',
};
const row = 'display:flex;align-items:flex-start';
const layouts = {
  block: 'display:block',
  flex: row,
  column: row + ';flex-direction:column',
  stretch: 'display:flex;flex-direction:column;align-items:stretch',
  'column-reverse': row + ';flex-direction:column-reverse',
  'row-reverse': row + ';flex-direction:row-reverse',
};
const sizes = [
  ['auto', 'auto'], ['min-content', 'auto'], ['max-content', 'fit-content'],
  ['fit-content', 'min-content'], ['auto', 'max-content'],
];
const main = Object.keys(contents).slice(0, 5);
const samples = [];
for (const content of Object.keys(contents)) {
  const core = main.includes(content);
  for (const tag of core ? ['div', 'button'] : ['div']) {
    for (const layout of Object.keys(layouts).slice(0, core ? 6 : 4)) {
      for (const [width, height] of sizes) {
        for (const parent of [52, 136, 214]) samples.push({ content, tag, layout, width, height, parent });
      }
    }
  }
}

// 카드와 부모, 안쪽 블록의 상자, 줄마다의 왼쪽 위치와 너비를 잰다.
async function measure(cases, { contents, layouts }) {
  const round = value => Math.round(value * 1000) / 1000;
  const frame = (element, origin = { x: 0, y: 0 }) => {
    const { x, y, width, height } = element.getBoundingClientRect();
    return [x - origin.x, y - origin.y, width, height].map(round);
  };
  if (cases) {
    document.body.replaceChildren();
    for (const { content, tag, layout, width, height, parent } of cases) {
      const container = document.createElement('div');
      const card = document.createElement(tag);
      container.style.cssText = layouts[layout] + ';width:' + parent + 'px';
      card.className = 'card';
      card.style.cssText = 'width:' + width + ';height:' + height;
      card.innerHTML = contents[content];
      container.append(card);
      document.body.append(container);
    }
  }
  await Promise.all([document.fonts.load('16px Ahem'), document.fonts.load('16px "Noto Sans KR"', '저장')]);
  await document.fonts.ready;
  if ([...document.fonts].some(font => font.status !== 'loaded')) throw new Error('고정 글꼴 로드 실패');
  await Promise.all([...document.images].map(image => image.decode()));
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  if (!cases) {
    return [...document.querySelectorAll('body div,body button,body img')].map(element => frame(element));
  }
  return [...document.querySelectorAll('.card')].map(card => {
    const origin = card.getBoundingClientRect();
    const boxes = [...card.querySelectorAll('*')]
      .filter(element => !['none', 'inline'].includes(getComputedStyle(element).display))
      .map(element => frame(element, origin));
    const walker = document.createTreeWalker(card, NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    const rows = [];
    while (walker.nextNode()) {
      let block = walker.currentNode.parentNode;
      while (getComputedStyle(block).display === 'inline') block = block.parentNode;
      range.selectNodeContents(walker.currentNode);
      for (const rect of range.getClientRects()) {
        if (rect.width <= 0) continue;
        const center = rect.y + rect.height / 2;
        const last = rows.at(-1);
        if (last?.block === block && Math.abs(last.center - center) < 12) {
          last.left = Math.min(last.left, rect.x);
          last.right = Math.max(last.right, rect.right);
        } else {
          rows.push({ block, center, left: rect.x, right: rect.right });
        }
      }
    }
    return {
      box: frame(card, card.parentNode.getBoundingClientRect()),
      outer: round(card.parentNode.getBoundingClientRect().height),
      boxes,
      lines: rows.map(line => [round(line.left - origin.x), round(line.right - line.left)]),
    };
  });
}

verifyReference('block-intrinsic-size', samples, measure, { contents, layouts }, { contents, layouts });
