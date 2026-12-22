// 겹친 Flex 자식의 그리기 순서를 고정 Chrome의 실제 픽셀로 측정한다.
// 사용법: SPINON_CHROMIUM_BIN=<절대 경로> node tools/css-reference/capture-c12-4-flex-paint-order.mjs [--write]
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { findChromiumExecutable, runChromiumPage } from './chromium-session.mjs';
import { CHILD_COLORS, readPaintOrder } from './paint-order-pixels.mjs';

const inputUrl = new URL('../../tests/fixtures/css/c12/flex-paint-order.json', import.meta.url);
const referenceUrl = new URL('../../tests/fixtures/css/references/c12-4-flex-paint-order.json', import.meta.url);
const COLUMNS = 84;
// 한 문서에 모든 장면을 넣으면 DevTools 명령 제한 시간을 넘으므로 나눠서 측정한다.
const BATCH = 588;

export function buildScenes(input) {
  const names = Object.keys(input.kinds);
  const pairs = names.flatMap((first) => names.map((second) => [first, second]));
  const scenes = [];
  for (const direction of Object.keys(input.directions)) {
    for (const kinds of [...pairs, ...input.triples]) {
      const orders = kinds.reduce((rows) => rows.flatMap((row) =>
        input.orders.map((order) => [...row, order])), [[]]);
      for (const order of orders) scenes.push({ direction, kinds, orders: order });
    }
  }
  return scenes;
}

function sceneHtml(input, scene, index) {
  const { size } = input;
  const x = (index % COLUMNS) * size;
  const y = Math.floor(index / COLUMNS) * size;
  const box = `width:${size}px;height:${size}px`;
  const replacements = {
    '{item}': `flex:0 0 ${size}px;${box};${input.directions[scene.direction]}`,
    '{absolute}': `position:absolute;left:0;top:0;${box}`,
    '{fixed}': `position:fixed;left:${x}px;top:${y}px;${box}`,
  };
  const children = scene.kinds.map((kind, child) => {
    const styles = input.kinds[kind].map((style) =>
      style.replace(/\{\w+\}/, (token) => replacements[token]));
    styles[0] += `;order:${scene.orders[child]}`;
    styles[styles.length - 1] += `;background-color:rgb(${CHILD_COLORS[child]})`;
    return styles.reduceRight((inner, style, depth) =>
      `<div ${depth === styles.length - 1 ? 'data-child' : 'data-item'}="${child}" style="${style}">${inner}</div>`, '');
  }).join('');
  return `<div class="scene" style="display:flex;position:absolute;z-index:0;left:${x}px;top:${y}px;${box};`
    + `flex-direction:${scene.direction};align-items:flex-start;justify-content:flex-start">${children}</div>`;
}

async function measureBatch(page, input, scenes) {
  const { size } = input;
  return readPaintOrder(page, {
    html: scenes.map((scene, index) => sceneHtml(input, scene, index)).join(''),
    width: COLUMNS * size,
    height: Math.ceil(scenes.length / COLUMNS) * size,
    scenes: scenes.map(({ kinds }, index) => ({
      count: kinds.length,
      point: [(index % COLUMNS) * size + size / 2, Math.floor(index / COLUMNS) * size + size / 2],
    })),
    checkBox: `const stage = scene.getBoundingClientRect();
      if (['x', 'y', 'width', 'height'].some((key) => rect[key] !== stage[key])) {
        throw new Error('자식이 장면과 정확히 겹치지 않습니다: ' + scene.outerHTML);
      }`,
  });
}

async function measure(input) {
  const scenes = buildScenes(input);
  const { captureResult } = await runChromiumPage({
    chromiumPath: await findChromiumExecutable(),
    onPage: async ({ page, browserVersion }) => {
      const observed = [];
      for (let start = 0; start < scenes.length; start += BATCH) {
        observed.push(...await measureBatch(page, input, scenes.slice(start, start + BATCH)));
      }
      return { browser: browserVersion.product, observed };
    },
  });
  const topToBottom = {};
  scenes.forEach(({ direction, kinds }, index) => {
    const rows = topToBottom[direction] ??= {};
    const key = kinds.join('+');
    rows[key] = rows[key] ? `${rows[key]} ${captureResult.observed[index]}` : captureResult.observed[index];
  });
  return { browser: captureResult.browser, topToBottom };
}

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const bytes = await readFile(inputUrl);
  const { browser, topToBottom } = await measure(JSON.parse(bytes));
  const inputSha256 = createHash('sha256').update(bytes).digest('hex');
  if (process.argv.includes('--write')) {
    await writeFile(referenceUrl, `${JSON.stringify({ browser, inputSha256, topToBottom }, null, 1)}\n`);
  } else {
    const reference = JSON.parse(await readFile(referenceUrl));
    assert.equal(inputSha256, reference.inputSha256, '입력이 기준을 만든 파일과 다릅니다.');
    assert.deepEqual(topToBottom, reference.topToBottom);
  }
  const count = Object.values(topToBottom).flatMap(Object.values).join(' ').split(' ').length;
  console.log(`${browser} · 겹친 Flex 장면 ${count}개 · 픽셀과 elementsFromPoint 일치`);
}
