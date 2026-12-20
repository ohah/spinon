// Chrome 기준값이 현재 입력과 맞는지 확인한다. 저장된 좌표와 캡처는 덮어쓰지 않는다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { read, runs, sha } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const session = 'spinon-image-ratio-' + process.pid;
const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...args], {
  encoding: 'utf8',
  maxBuffer: 8 * 1024 * 1024,
  timeout: 60_000,
});

function evaluate(fn, data) {
  const snippet = '(' + fn.toString() + ')(' + JSON.stringify(data) + ')';
  return JSON.parse(call('eval', snippet));
}

async function measureScene(changed) {
  if (changed) {
    const first = document.querySelector('#first');
    if (first.getAttribute('style') !== changed.from) throw new Error('첫 이미지의 초기 값이 다릅니다');
    first.setAttribute('style', changed.to);
  }
  await Promise.all([...document.images].map(i => i.decode()));
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  return {
    agent: navigator.userAgent,
    viewport: [innerWidth, innerHeight, devicePixelRatio],
    frames: Array.from(document.querySelectorAll('body div, body img'), e => {
      const { x, y, width, height } = e.getBoundingClientRect();
      const item = { box: [x, y, width, height] };
      if (e.tagName === 'IMG') {
        item.ratio = getComputedStyle(e).aspectRatio;
        item.natural = [e.naturalWidth, e.naturalHeight];
      }
      return item;
    }),
  };
}

// CSS에서 사용한 장면과 같은 문서에서 측정한다. 크기와 계산 비율은 Chrome이 결정한다.
async function measureParents(samples) {
  const original = document.images[0];
  document.body.replaceChildren();
  const all = samples.map(([parent, style]) => {
    const row = document.createElement('div');
    row.className = 'row';
    const box = document.createElement('div');
    const image = document.createElement('img');
    box.style.cssText = parent;
    image.src = original.src;
    image.style.cssText = style + ';aspect-ratio:2';
    box.append(image);
    row.append(box);
    document.body.append(row);
    return { parent, style, image };
  });
  await Promise.all(all.map(({ image }) => image.decode()));
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  return all.map(({ parent, style, image }) => {
    const { x, y, width, height } = image.getBoundingClientRect();
    const bounds = image.parentElement.getBoundingClientRect();
    return { parent, style, box: [x - bounds.x, y - bounds.y, width, height], outer: [bounds.width, bounds.height] };
  });
}

async function measureCases(cases) {
  const original = document.images[0];
  document.body.replaceChildren();
  const all = [];
  for (const layout of ['block', 'flex', 'grid', 'column', 'row-reverse', 'column-reverse']) {
    for (const [size, ratio] of cases) {
      const box = document.createElement('div');
      const image = document.createElement('img');
      const row = document.createElement('div');
      row.className = 'row';
      const flex = !['block', 'grid'].includes(layout);
      Object.assign(box.style, {
        display: flex ? 'flex' : layout,
        width: '120px',
        height: '96px',
      });
      if (flex) {
        box.style.alignItems = 'flex-start';
        box.style.flexDirection = layout === 'flex' ? 'row' : layout;
      } else if (layout === 'grid') {
        box.style.gridTemplateColumns = '120px';
        box.style.gridTemplateRows = '96px';
      }
      image.src = original.src;
      image.style.cssText = size + ';aspect-ratio:' + ratio;
      box.append(image);
      row.append(box);
      document.body.append(row);
      all.push({ layout, size, ratio, image });
    }
  }
  await Promise.all([...document.images].map(i => i.decode()));
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  return all.map(({ layout, size, ratio, image }) => {
    const { width, height } = image.getBoundingClientRect();
    return { layout, size, ratio, box: [width, height], computed: getComputedStyle(image).aspectRatio };
  });
}

function verify(name) {
  const path = 'tests/fixtures/css/c14/' + name;
  const ref = 'tests/fixtures/css/references/' + name;
  const expected = JSON.parse(read(ref + '.json'));
  const baseline = JSON.parse(read(ref + '-cases.json'));
  const update = read(path + '-update.js');
  assert.equal(sha(read(path + '.html')), expected.inputSha256);
  assert.equal(sha(update), expected.updateSha256);
  const script = update.toString();
  const from = script.match(/getAttribute\("style"\) !== "([^"]+)"/)?.[1];
  const to = script.match(/setAttribute\("style", "([^"]+)"\)/)?.[1];
  assert.ok(from && to && from !== to);

  call('open', new URL('../../' + path + '.html', import.meta.url).href);
  call('set', 'viewport', ...expected.viewport.map(String));
  call('snapshot', '-i');
  for (const state of ['initial', 'changed']) {
    const { agent, viewport, frames } = evaluate(measureScene, state === 'initial' ? null : { from, to });
    assert.equal(agent, expected.agent);
    assert.deepEqual(viewport, expected.viewport);
    assert.deepEqual(frames, expected[state]);
  }

  // 기준 파일의 box와 computed는 브라우저에 보내지 않는다.
  const cases = baseline.filter(c => c.layout === 'block').map(c => [c.size, c.ratio]);
  const actual = evaluate(measureCases, cases);
  const key = item => JSON.stringify([item.layout, item.size, item.ratio]);
  const byInput = new Map(actual.map(item => [key(item), item]));
  assert.equal(actual.length, baseline.length);
  assert.equal(byInput.size, baseline.length);
  for (const item of baseline) {
    assert.deepEqual(byInput.get(key(item)), item);
    byInput.delete(key(item));
  }
  assert.equal(byInput.size, 0);
  if (name === 'image-percent-limits' || name === 'image-math-limits' || name === 'image-size-math') {
    const parents = JSON.parse(read('tests/fixtures/css/references/' + name + '-parents.json'));
    const inputs = parents.map(({ parent, style }) => [parent, style]);
    assert.equal(new Set(inputs.map(v => JSON.stringify(v))).size, name === 'image-percent-limits' ? 16 : 22);
    assert.deepEqual(evaluate(measureParents, inputs), parents);
    console.log('부모 콘텐츠와 Grid 영역 기준', parents.length, '개 일치');
  }
  console.log(name, '전후 위치 일치 · 조합', actual.length, '개 일치');
}

// 둘째 줄 첫 이미지 너비만 바꾸며 Chrome의 소수 좌표와 실제 PNG 경계를 대조한다.
async function rowBounds(width) {
  const row = [...document.images].slice(3, 7);
  row[0].style.cssText = 'width:' + width + 'px;aspect-ratio:2';
  await Promise.all(row.map(image => image.decode()));
  await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
  return row.map(image => {
    const { left, right, top, bottom } = image.getBoundingClientRect();
    return [left, right, top, bottom];
  });
}

function verifyChromeEdges() {
  const dir = mkdtempSync(join(tmpdir(), 'spinon-image-edges-'));
  const png = join(dir, 'row.png');
  let total = 0;
  let different = 0;
  try {
    for (const scale of [2.625, 3]) {
      call('open', new URL('../../tests/fixtures/css/c14/image-math-limits.html', import.meta.url).href);
      call('set', 'viewport', '360', '780', String(scale));
      call('snapshot', '-i');
      for (const width of [63, 63.1875, 63.25, 63.5, 63.75, 64]) {
        const boxes = evaluate(rowBounds, width);
        assert.equal(boxes.length, 4);
        assert.equal(boxes[0][1] - boxes[0][0], width);
        call('screenshot', png);
        const image = decodeRgbaPng(readFileSync(png));
        const px = value => Math.floor(value * scale);
        const edges = (a, b, channel) => {
          const bands = runs(px(a - 3), px(b + 3), p => Math.abs(channel(p) - 64) <= 2);
          assert.equal(bands.length, 1);
          return bands[0];
        };
        for (const box of boxes) {
          const [x, right, y, bottom] = box;
          const measured = [
            ...edges(x, right, p => image.getPixel(p, px(y + 8))[2]),
            ...edges(y, bottom, p => image.getPixel(px(x + 8), p)[2]),
          ];
          for (const [i, edge] of measured.entries()) {
            if (Math.abs(edge - box[i] * scale) > 1) different++;
            assert.ok(Math.abs(edge - Math.round(box[i]) * scale) <= 1, JSON.stringify({ scale, width, edge, box, i }));
            total++;
          }
        }
      }
    }
    assert.equal(total, 192);
    assert.ok(different > 0, '반올림 순서가 다른 입력이 필요합니다');
    console.log('Chrome 소수 경계', total, '개 일치 · CSS 좌표를 바로 확대하면', different, '개 차이');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

call('open', 'about:blank');
try {
  verify('image-ratio');
  verify('image-ratio-limits');
  verify('image-percent-limits');
  verify('image-math-limits');
  verify('image-size-math');
  verifyChromeEdges();
} finally {
  call('close');
}
