import { read } from './flex-grid-width-checks.mjs';
import { verifyReference } from './intrinsic-width-browser.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const contents = {
  text: 'HHH',
  wrap: 'HHH HH HH',
  inline: 'H<span style="font-size:12px">HH</span>',
  blocks: '<div>HHH HH</div><div>HH</div>',
  mixed: 'HHH<div>HH</div>H',
  margins: '<p style="margin:12px 0">HH</p><p style="margin:4px 0">H</p>',
  nested: '<div style="padding:3px"><div>HH</div></div>',
  percent: '<div style="height:50%">HH</div>',
  flex: '<div style="display:flex;gap:4px"><div>HH</div><div>H</div></div>',
  image: '<img alt="" src="' + png + '" style="display:block"><div>HH</div>',
  hidden: 'HHH<div style="display:none">H</div>',
  empty: '',
};
const sizes = {
  auto: '',
  tall: 'height:90px',
  odd: 'height:91px',
  short: 'height:20px',
  minimum: 'min-height:90px',
  maximum: 'max-height:30px',
  percent: 'height:75%',
  padding: 'height:90px;padding:2px 8px 10px',
  content: 'height:90px;box-sizing:content-box',
  clip: 'height:90px;overflow:hidden',
};
const layouts = {
  block: 'display:block;height:120px',
  stretch: 'display:flex;height:100px',
  column: 'display:flex;flex-direction:column;height:130px',
  center: 'display:flex;height:100px;align-items:center',
  baseline: 'display:flex;align-items:baseline',
  last: 'display:flex;align-items:last baseline',
};
const samples = [];
for (const [tag, display, names] of [
  ['button', 'block', Object.keys(contents)],
  ['button', 'inline-block', ['text', 'blocks']],
  ['button', 'flex', ['text']],
  ['button', 'flex;flex-wrap:wrap', ['text']],
  ['button', 'flex;flex-direction:column', ['text']],
  ['div', 'block', ['text', 'blocks', 'mixed']],
]) {
  for (const content of names) {
    for (const size of Object.keys(sizes)) {
      for (const layout of Object.keys(layouts)) {
        // 블록 부모에 놓인 inline-block 버튼은 아직 배치하지 않는다.
        if (display === 'inline-block' && layout === 'block') continue;
        // 높이가 자동인 글자 상자를 줄보다 낮게 만드는 조합도 아직 배치하지 않는다.
        const row = display === 'flex' || display.endsWith('wrap');
        if (row && size === 'short' || (row || tag === 'div' && content === 'text') && size === 'maximum') continue;
        samples.push({ tag, display, content, size, layout });
      }
    }
  }
}

// 카드와 안쪽 블록의 상자, 줄마다의 글자 기준선을 잰다.
async function measure(cases, { contents, sizes, layouts }) {
  const round = value => Math.round(value * 1000) / 1000;
  const frame = (element, origin = { x: 0, y: 0 }) => {
    const { x, y, width, height } = element.getBoundingClientRect();
    return [x - origin.x, y - origin.y, width, height].map(round);
  };
  if (cases) {
    document.body.replaceChildren();
    for (const { tag, display, content, size, layout } of cases) {
      const container = document.createElement('div');
      const card = document.createElement(tag);
      container.style.cssText = layouts[layout] + ';width:240px';
      card.className = 'card';
      card.style.cssText = 'display:' + display + ';' + sizes[size];
      card.innerHTML = contents[content];
      container.append(card);
      if (layout === 'baseline' || layout === 'last') {
        const peer = document.createElement('div');
        peer.style.cssText = 'font-family:Ahem;font-size:32px;line-height:60px';
        peer.textContent = 'H';
        container.append(peer);
      }
      document.body.append(container);
    }
  }
  await Promise.all([document.fonts.load('16px Ahem'), document.fonts.load('16px "Noto Sans KR"', '저장')]);
  await document.fonts.ready;
  if ([...document.fonts].some(font => font.status !== 'loaded')) throw new Error('고정 글꼴 로드 실패');
  await Promise.all([...document.images].map(image => image.decode()));
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));

  // Ahem의 윗부분은 글자 크기의 0.8배이며 Chrome은 이를 정수로 반올림한다.
  const range = document.createRange();
  const baselines = (nodes, top) => {
    const values = new Set();
    for (const node of nodes) {
      range.selectNodeContents(node);
      for (const rect of range.getClientRects()) {
        if (rect.width > 0) values.add(round(rect.y + Math.round(rect.height * 0.8) - top));
      }
    }
    return [...values].sort((a, b) => a - b);
  };
  if (!cases) {
    return [...document.querySelectorAll('body div,body button')].map(element => ({
      box: frame(element),
      baselines: baselines([...element.childNodes].filter(node => node.nodeType === 3 && node.data.trim()), 0),
    }));
  }
  return [...document.querySelectorAll('.card')].map(card => {
    const origin = card.getBoundingClientRect();
    const walker = document.createTreeWalker(card, NodeFilter.SHOW_TEXT);
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    return {
      box: frame(card, card.parentNode.getBoundingClientRect()),
      outer: round(card.parentNode.getBoundingClientRect().height),
      boxes: [...card.querySelectorAll('*')]
        .filter(element => !['none', 'inline'].includes(getComputedStyle(element).display))
        .map(element => frame(element, origin)),
      baselines: baselines(nodes, origin.y),
    };
  });
}

const tables = { contents, sizes, layouts };
verifyReference('button-content-alignment', samples, measure, tables, tables);
