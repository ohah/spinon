import { verifyReference } from './intrinsic-width-browser.mjs';

// 카드와 안쪽 블록의 상자, 줄마다의 글자 기준선을 잰다.
async function measure(cases, { rules, tables, container, wrappers, peers }) {
  const round = value => Math.round(value * 1000) / 1000;
  const frame = (element, origin = { x: 0, y: 0 }) => {
    const { x, y, width, height } = element.getBoundingClientRect();
    return [x - origin.x, y - origin.y, width, height].map(round);
  };
  if (cases) {
    document.body.replaceChildren();
    for (const sample of cases) {
      const parent = document.createElement('div');
      const card = document.createElement(sample.tag);
      parent.style.cssText = tables.layouts[sample.layout] + ';' + container;
      card.className = 'card';
      card.style.cssText = rules
        .map(([key, table]) => table ? tables[table][sample[key]] : key + ':' + sample[key]).join(';');
      if (sample.tag === 'img') Object.assign(card, { alt: '', src: tables.contents[sample.content] });
      else card.innerHTML = tables.contents[sample.content];
      parent.append(card);
      const peer = peers[sample.layout];
      if (peer) {
        const element = document.createElement('div');
        element.style.cssText = peer.style;
        element.textContent = peer.text;
        parent.append(element);
      }
      const wrapper = document.createElement('div');
      wrapper.style.cssText = wrappers[sample.layout] ?? '';
      wrapper.append(parent);
      document.body.append(wrapper);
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
      outer: frame(card.parentNode).slice(2),
      boxes: [...card.querySelectorAll('*')]
        .filter(element => !['none', 'inline'].includes(getComputedStyle(element).display))
        .map(element => frame(element, origin)),
      baselines: baselines(nodes, origin.y),
    };
  });
}

/** 조건표의 스타일을 합쳐 카드를 만들고 두 상태의 화면과 조건별 기준을 확인한다. */
export function verifyBoxes(name, samples, { rules, tables, container = '', wrappers = {}, peers = {}, folder }) {
  verifyReference(name, samples, measure, { rules, tables, container, wrappers, peers },
    folder ? { folder, ...tables } : tables);
}
