// 겹친 Flex 자식의 그리기 순서를 고정 Chrome의 실제 픽셀로 측정한다.
// 사용법: SPINON_CHROMIUM_BIN=<절대 경로> node tools/css-reference/capture-c12-4-flex-paint-order.mjs [--write]
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { findChromiumExecutable, runChromiumPage } from './chromium-session.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const inputUrl = new URL('../../tests/fixtures/css/c12/flex-paint-order.json', import.meta.url);
const referenceUrl = new URL('../../tests/fixtures/css/references/c12-4-flex-paint-order.json', import.meta.url);
const COLORS = [[40, 102, 246], [229, 72, 77], [40, 167, 69]];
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
    styles[styles.length - 1] += `;background-color:rgb(${COLORS[child]})`;
    return styles.reduceRight((inner, style, depth) =>
      `<div ${depth === styles.length - 1 ? 'data-child' : 'data-item'}="${child}" style="${style}">${inner}</div>`, '');
  }).join('');
  return `<div class="scene" style="display:flex;position:absolute;z-index:0;left:${x}px;top:${y}px;${box};`
    + `flex-direction:${scene.direction};align-items:flex-start;justify-content:flex-start">${children}</div>`;
}

async function measureBatch(page, input, scenes) {
  const half = input.size / 2;
  const width = COLUMNS * input.size;
  const height = Math.ceil(scenes.length / COLUMNS) * input.size;
  const evaluate = async (expression) => {
    const { result, exceptionDetails } = await page.send('Runtime.evaluate', { expression, returnByValue: true });
    assert.equal(exceptionDetails, undefined, JSON.stringify(exceptionDetails));
    return result.value;
  };
  await page.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  const html = scenes.map((scene, index) => sceneHtml(input, scene, index)).join('');
  const hits = await evaluate(`(() => {
    document.body.style.margin = '0';
    document.body.innerHTML = ${JSON.stringify(html)};
    return [...document.body.children].map((scene) => {
      const stage = scene.getBoundingClientRect();
      for (const box of scene.querySelectorAll('[data-child]')) {
        const rect = box.getBoundingClientRect();
        if (['x', 'y', 'width', 'height'].some((key) => rect[key] !== stage[key])) {
          throw new Error('자식이 장면과 정확히 겹치지 않습니다: ' + scene.outerHTML);
        }
      }
      const stack = document.elementsFromPoint(stage.x + ${half}, stage.y + ${half});
      return {
        painted: stack.filter((element) => element.dataset.child).map((element) => element.dataset.child).join(''),
        target: stack[0].dataset.child ?? 'i' + stack[0].dataset.item,
      };
    });
  })()`);
  // 맨 위 상자를 하나씩 숨기면 가려진 상자의 순서까지 픽셀로 읽을 수 있다.
  const observed = scenes.map(() => '');
  for (let depth = 0; depth < COLORS.length; depth += 1) {
    const { data } = await page.send('Page.captureScreenshot', { format: 'png' });
    const image = decodeRgbaPng(Buffer.from(data, 'base64'));
    assert.deepEqual([image.width, image.height], [width, height]);
    scenes.forEach((scene, index) => {
      if (depth >= scene.kinds.length) return;
      const pixel = image.getPixel((index % COLUMNS) * input.size + half,
        Math.floor(index / COLUMNS) * input.size + half);
      const child = COLORS.findIndex((color) => color.every((channel, i) => channel === pixel[i]));
      assert.notEqual(child, -1, `알 수 없는 색입니다: ${pixel} ${JSON.stringify(scene)}`);
      observed[index] += child;
    });
    await evaluate(`${JSON.stringify(observed)}.forEach((order, index) => {
      document.body.children[index].querySelector('[data-child="' + order.at(-1) + '"]').style.visibility = 'hidden';
    })`);
  }
  assert.deepEqual(hits.map(({ painted }) => painted), observed, 'elementsFromPoint와 픽셀 순서가 다릅니다.');
  // 투명한 바깥 항목이 앞에 있으면 입력 대상은 맨 위에 칠한 상자가 아니라 그 항목이다.
  return observed.map((order, index) =>
    (hits[index].target === order[0] ? order : `${order}@${hits[index].target}`));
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
