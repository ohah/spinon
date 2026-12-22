// 겹친 상자가 그려진 순서를 화면 픽셀로 읽는다.
import assert from 'node:assert/strict';
import { decodeRgbaPng } from './read-png-rgba.mjs';

/** 장면 안의 순서대로 자식에 칠하는 색이다. */
export const CHILD_COLORS = [
  [40, 102, 246], [229, 72, 77], [40, 167, 69], [245, 166, 35], [142, 68, 173], [20, 184, 166], [244, 114, 182],
];

/**
 * 장면마다 한 지점에서 위에 보이는 순서로 자식 번호를 이어 붙여 돌려준다.
 * `html`의 최상위 요소가 장면이고 색을 칠한 자식에 `data-child`, 투명한 바깥 항목에 `data-item`이 있다.
 * 입력 대상이 맨 위에 칠한 자식이 아니면 `@` 뒤에 그 요소를 적는다.
 */
export async function readPaintOrder(page, { html, width, height, scenes, checkBox = '' }) {
  const evaluate = async (expression) => {
    const { result, exceptionDetails } = await page.send('Runtime.evaluate', { expression, returnByValue: true });
    assert.equal(exceptionDetails, undefined, JSON.stringify(exceptionDetails));
    return result.value;
  };
  await page.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  const hits = await evaluate(`((points) => {
    document.body.style.margin = '0';
    document.body.innerHTML = ${JSON.stringify(html)};
    return [...document.body.children].map((scene, index) => {
      const [x, y] = points[index];
      for (const box of scene.querySelectorAll('[data-child]')) {
        const rect = box.getBoundingClientRect();
        if (x <= rect.left || x >= rect.right || y <= rect.top || y >= rect.bottom) {
          throw new Error('측정 지점에서 겹치지 않는 자식이 있습니다: ' + scene.outerHTML);
        }
        ${checkBox}
      }
      const stack = document.elementsFromPoint(x, y);
      return {
        painted: stack.filter((element) => element.dataset.child).map((element) => element.dataset.child).join(''),
        target: stack[0].dataset.child ?? 'i' + stack[0].dataset.item,
      };
    });
  })(${JSON.stringify(scenes.map(({ point }) => point))})`);
  assert.equal(hits.length, scenes.length);
  // 맨 위 상자를 하나씩 숨기면 가려진 상자의 순서까지 픽셀로 읽을 수 있다.
  const observed = scenes.map(() => '');
  for (let depth = 0; depth < Math.max(...scenes.map(({ count }) => count)); depth += 1) {
    const { data } = await page.send('Page.captureScreenshot', { format: 'png' });
    const image = decodeRgbaPng(Buffer.from(data, 'base64'));
    assert.deepEqual([image.width, image.height], [width, height]);
    scenes.forEach(({ count, point }, index) => {
      if (depth >= count) return;
      const pixel = image.getPixel(...point);
      const child = CHILD_COLORS.findIndex((color) => color.every((channel, i) => channel === pixel[i]));
      assert.notEqual(child, -1, `알 수 없는 색입니다: ${pixel} 장면 ${index}`);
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
