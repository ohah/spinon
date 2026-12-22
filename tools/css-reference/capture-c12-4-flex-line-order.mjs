// 여러 줄로 나뉜 Flex에서 겹친 항목의 그리기 순서를 고정 Chrome의 실제 픽셀로 측정한다.
// 사용법: SPINON_CHROMIUM_BIN=<절대 경로> node tools/css-reference/capture-c12-4-flex-line-order.mjs [--write]
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { findChromiumExecutable, runChromiumPage } from './chromium-session.mjs';
import { CHILD_COLORS, readPaintOrder } from './paint-order-pixels.mjs';

const inputUrl = new URL('../../tests/fixtures/css/c12/flex-line-order.json', import.meta.url);
const referenceUrl = new URL('../../tests/fixtures/css/references/c12-4-flex-line-order.json', import.meta.url);
const COLUMNS = 16;

/** 방향과 줄바꿈마다 네 자식의 종류와 order를 바꾼 장면을 만든다. */
export function buildScenes(input) {
  const kinds = Array.from({ length: input.kinds.length ** 4 }, (_, index) =>
    [64, 16, 4, 1].map((place) => input.kinds[Math.floor(index / place) % input.kinds.length]));
  return input.directions.flatMap((direction) => input.wraps.map((wrap) => ({
    key: `${direction} ${wrap}`,
    scenes: kinds.flatMap((kinds) => input.orders.map((orders) => ({ kinds, orders }))),
  })));
}

/** 한 쌓임 맥락에 놓인 두 Flex와 그 안의 Flex에 방향과 줄바꿈을 조합한다. */
export function nestedHtml({ flows, tree, flex, leaf }) {
  return flows.flatMap((first) => flows.map((second) => {
    const values = { flex, leaf, first, second };
    const fill = (style) => style.replace(/\{(\w+)\}/g, (_, name) => values[name]);
    const build = (parent, place = '') => tree.map((node, index) => {
      if (node.parent !== parent) return '';
      const [paint, color] = node.child === undefined ? ['', '']
        : [` data-child="${node.child}"`, `;background-color:rgb(${CHILD_COLORS[node.child]})`];
      return `<div${paint} style="${fill(node.style)}${color}${place}">${build(index)}</div>`;
    }).join('');
    return (place) => build(null, place);
  }));
}

const input = JSON.parse(await readFile(inputUrl));
const { captureResult } = await runChromiumPage({
  chromiumPath: await findChromiumExecutable(),
  onPage: async ({ page, browserVersion }) => {
    const topToBottom = {};
    for (const { key, scenes } of buildScenes(input)) {
      const place = (index) => [(index % COLUMNS) * input.cell, Math.floor(index / COLUMNS) * input.cell];
      const html = scenes.map(({ kinds, orders }, index) => {
        const [x, y] = place(index);
        const children = kinds.map((kind, child) => {
          const style = kind.replace(/\{(\w+)\}/, (_, name) => input[name]);
          return `<div data-child="${child}" style="${style};order:${orders[child]};background-color:rgb(${CHILD_COLORS[child]})"></div>`;
        }).join('');
        return `<div style="${input.container};flex-flow:${key};left:${x}px;top:${y}px">${children}</div>`;
      }).join('');
      topToBottom[key] = (await readPaintOrder(page, {
        html,
        width: COLUMNS * input.cell,
        height: Math.ceil(scenes.length / COLUMNS) * input.cell,
        scenes: scenes.map((_, index) => ({ count: 4, point: place(index).map((start) => start + input.point) })),
      })).join(' ');
    }
    const { cell, point, tree } = input.nested;
    const place = (index) => [(index % COLUMNS) * cell, Math.floor(index / COLUMNS) * cell];
    const nestedScenes = nestedHtml(input.nested);
    const nested = await readPaintOrder(page, {
      html: nestedScenes.map((build, index) => {
        const [x, y] = place(index);
        return build(`;left:${x}px;top:${y}px`);
      }).join(''),
      width: COLUMNS * cell,
      height: Math.ceil(nestedScenes.length / COLUMNS) * cell,
      scenes: nestedScenes.map((_, index) => ({
        count: tree.filter(({ child }) => child !== undefined).length,
        point: place(index).map((start) => start + point),
      })),
    });
    return { browser: browserVersion.product, topToBottom, nested: nested.join(' ') };
  },
});
const reference = {
  browser: captureResult.browser,
  inputSha256: createHash('sha256').update(await readFile(inputUrl)).digest('hex'),
  topToBottom: captureResult.topToBottom,
  nested: captureResult.nested,
};
if (process.argv.includes('--write')) {
  await writeFile(referenceUrl, `${JSON.stringify(reference, null, 1)}\n`);
} else {
  assert.deepEqual(reference, JSON.parse(await readFile(referenceUrl)));
}
const count = [...Object.values(reference.topToBottom), reference.nested].join(' ').split(' ').length;
console.log(`${reference.browser} · 줄이 나뉜 Flex 장면 ${count}개 · 픽셀과 elementsFromPoint 일치`);
