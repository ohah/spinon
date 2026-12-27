import { verifyReference } from './intrinsic-width-browser.mjs';

// 카드와 안쪽 블록의 상자, 줄마다의 글자 기준선을 잰다.
// texts를 켜면 텍스트 노드마다 각 줄의 왼쪽 끝과 기준선, 너비도 잰다.
// words를 켜면 공백으로 나눈 낱말마다 같은 값을 잰다.
// inlines를 켜면 인라인 요소마다 줄에서 차지하는 테두리 상자를 잰다.
// fonts를 켜면 보이는 요소마다 글꼴의 모양과 굵기, 크기를 적는다.
// monospace를 켜면 이 글꼴의 요소를 크기는 그대로 두고 고정 글꼴로 바꾼 뒤에 잰다.
// Chrome은 브라우저의 언어에 따라 6px나 10px보다 작은 글자를 키운다. 그런 글자가 있는 조건은 기준에서 뺀다.
async function measure(cases, { rules, tables, container, wrappers, peers, texts, words, fonts, inlines, scene, monospace }) {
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
  const tiny = new Set();
  if (monospace) {
    const all = [...document.body.querySelectorAll('*')];
    // 앞의 상태를 재면서 고정한 글꼴을 풀어야 바뀐 크기를 읽는다.
    for (const { style } of all) {
      for (const name of ['font-size', 'font-family']) if (style.getPropertyPriority(name) === 'important') style.removeProperty(name);
    }
    const elements = all.map(element => [element, getComputedStyle(element).fontSize]);
    for (const [element, size] of elements) {
      if (parseFloat(size) <= 10) tiny.add(element.closest('.card'));
      element.style.setProperty('font-size', size, 'important');
      element.style.setProperty('font-family', 'Ahem,"Noto Sans KR"', 'important');
    }
  }
  await Promise.all([document.fonts.load('16px Ahem'), document.fonts.load('16px "Noto Sans KR"', '저장')]);
  await document.fonts.ready;
  if ([...document.fonts].some(font => font.status !== 'loaded')) throw new Error('고정 글꼴 로드 실패');
  await Promise.all([...document.images].map(image => image.decode()));
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));

  // Ahem의 윗부분은 글자 크기의 0.8배이며 Chrome은 이를 정수로 반올림한다.
  const range = document.createRange();
  // 키운 상자 안에서는 원래 크기에서 반올림한 다음 키운다.
  const growth = node => {
    let ratio = 1;
    for (let element = node.parentElement; element; element = element.parentElement) {
      const { transform, scale } = getComputedStyle(element);
      const { a, b, c, d } = new DOMMatrix(transform);
      // 돌리거나 기울이거나 뒤집은 글의 기준선은 사각형에서 알 수 없다.
      if (b || c || a !== d || a < 0) return 0;
      ratio *= a * (parseFloat(scale) || 1);
    }
    return ratio;
  };
  const baselineOf = (rect, ratio) => rect.y + Math.round(rect.height / ratio * 0.8) * ratio;
  const baselines = (nodes, top) => {
    const values = new Set();
    for (const node of nodes) {
      range.selectNodeContents(node);
      const ratio = growth(node);
      if (!ratio) continue;
      for (const rect of range.getClientRects()) {
        if (rect.width > 0) values.add(round(baselineOf(rect, ratio) - top));
      }
    }
    return [...values].sort((a, b) => a - b);
  };
  const lineRects = origin => {
    const lines = new Map();
    const ratio = growth(range.startContainer);
    if (!ratio) return [];
    for (const rect of range.getClientRects()) {
      if (rect.width <= 0) continue;
      const y = round(baselineOf(rect, ratio) - origin.y);
      const [left, right] = lines.get(y) ?? [Infinity, -Infinity];
      lines.set(y, [Math.min(left, rect.left), Math.max(right, rect.right)]);
    }
    return [...lines].map(([y, [left, right]]) => [round(left - origin.x), y, round(right - left)]);
  };
  const fragments = (nodes, origin) => nodes.flatMap(node => {
    range.selectNodeContents(node);
    return lineRects(origin);
  });
  const wordFragments = (nodes, origin) => nodes.flatMap(node => [...node.data.matchAll(/\S+/g)].flatMap(word => {
    range.setStart(node, word.index);
    range.setEnd(node, word.index + word[0].length);
    return lineRects(origin);
  }));
  const inlineRects = (parent, origin) => [...parent.querySelectorAll('*')]
    .filter(element => getComputedStyle(element).display === 'inline').map(element => [...element.getClientRects()]
      .map(({ x, y, width, height }) => [x - origin.x, y - origin.y, width, height].map(round)));
  if (!cases) {
    // 인라인 요소 안의 글자도 그 요소를 담은 블록의 글자로 센다.
    const display = element => getComputedStyle(element).display;
    const inlineText = element => [...element.childNodes].flatMap(node => {
      if (node.nodeType === 3) return node.data.trim() ? [node] : [];
      return node.nodeType === 1 && display(node) === 'inline' ? inlineText(node) : [];
    });
    return [...document.querySelectorAll(scene)]
      .filter(element => !['none', 'inline'].includes(display(element))).map(element => ({
      box: frame(element),
      baselines: baselines(inlineText(element), 0),
      ...texts && {
        texts: fragments([...element.childNodes].filter(node => node.nodeType === 3), { x: 0, y: 0 }),
      },
      ...inlines && { inlines: inlineRects(element, { x: 0, y: 0 }) },
    }));
  }
  return [...document.querySelectorAll('.card')].map(card => {
    const origin = card.getBoundingClientRect();
    const walker = document.createTreeWalker(card, NodeFilter.SHOW_TEXT);
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    return {
      ...tiny.has(card) && { tiny: true },
      box: frame(card, card.parentNode.getBoundingClientRect()),
      outer: frame(card.parentNode).slice(2),
      // `br`은 `display`와 관계없이 상자가 아니라 줄바꿈이다.
      boxes: [...card.querySelectorAll('*:not(br)')]
        .filter(element => !['none', 'inline'].includes(getComputedStyle(element).display))
        .map(element => frame(element, origin)),
      baselines: baselines(nodes, origin.y),
      ...texts && { texts: fragments(nodes, origin) },
      ...words && { words: wordFragments(nodes, origin) },
      ...inlines && { inlines: inlineRects(card, origin) },
      ...fonts && {
        fonts: [...card.querySelectorAll('*')].filter(element => element.checkVisibility()).map(element => {
          const { fontStyle, fontWeight, fontSize } = getComputedStyle(element);
          return [fontStyle, Number(fontWeight), round(parseFloat(fontSize))];
        }),
      },
    };
  });
}

/** 조건표의 스타일을 합쳐 카드를 만들고 두 상태의 화면과 조건별 기준을 확인한다. */
export function verifyBoxes(name, samples, options) {
  const {
    rules, tables, container = '', wrappers = {}, peers = {}, folder, texts = false, words = false, fonts = false, inlines = false,
    scene = 'body div,body button', monospace = false,
  } = options;
  verifyReference(name, samples, measure, { rules, tables, container, wrappers, peers, texts, words, fonts, inlines, scene, monospace },
    folder ? { folder, ...tables } : tables);
}
