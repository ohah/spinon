// 모바일 앱에서 그릴 겹친 Flex 장면을 고정 Chrome에서 같은 JavaScript로 실행해 기준을 만든다.
// 사용법: SPINON_CHROMIUM_BIN=<절대 경로> node tools/css-reference/capture-c12-4-flex-order-surface.mjs [flex-order-surface|flex-line-surface] [--write] [--png <경로>]
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { buildC124RuntimeMatrix } from './build-c12-4-runtime-matrix.mjs';
import { findChromiumExecutable, runChromiumPage } from './chromium-session.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const fixtureId = process.argv.includes('flex-line-surface') ? 'flex-line-surface' : 'flex-order-surface';
const fixtureUrl = new URL(`../../tests/fixtures/css/c12/${fixtureId}.json`, import.meta.url);
const referenceUrl = new URL(`../../tests/fixtures/css/references/c12-4-${fixtureId}.json`, import.meta.url);
const digest = (value) => createHash('sha256').update(value).digest('hex');

const fixtureBytes = await readFile(fixtureUrl);
const fixture = JSON.parse(fixtureBytes);
const matrix = await buildC124RuntimeMatrix();
const scene = matrix.additionalSurfaceCases.find(({ id }) => id === fixtureId);
const { width, height } = matrix.viewportCssPx;
const points = fixture.samples.map(({ xCssPx, yCssPx }) => [matrix.stage.x + xCssPx, matrix.stage.y + yCssPx]);

const { captureResult } = await runChromiumPage({
  chromiumPath: await findChromiumExecutable(),
  onPage: async ({ page, browserVersion }) => {
    await page.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    const { result, exceptionDetails } = await page.send('Runtime.evaluate', {
      returnByValue: true,
      // 앱의 문서에는 html·body가 없으므로 루트를 body 안에 놓고 기본 여백만 없앤다.
      expression: `(() => {
        document.body.style.margin = '0';
        document.appendChild = (root) => document.body.appendChild(root);
        ${scene.source};
        delete document.appendChild;
        return {
          dpr: devicePixelRatio,
          viewport: [innerWidth, innerHeight],
          nodes: ${JSON.stringify(scene.nodeIds)}.map((id) => {
            const { x, y, width, height } = document.getElementById(id).getBoundingClientRect();
            return [id, [x, y, width, height]];
          }),
          hits: ${JSON.stringify(points)}.map(([x, y]) => document.elementsFromPoint(x, y)
            .filter((element) => element.hasAttribute('data-c124-matrix-node')).map(({ id }) => id)),
        };
      })()`,
    });
    assert.equal(exceptionDetails, undefined, JSON.stringify(exceptionDetails));
    const { data } = await page.send('Page.captureScreenshot', { format: 'png' });
    return { ...result.value, chromium: browserVersion.product.replace('Chrome/', ''), png: Buffer.from(data, 'base64') };
  },
});

const { png, chromium, dpr, viewport, nodes, hits } = captureResult;
const image = decodeRgbaPng(png);
assert.deepEqual([image.width, image.height], [width, height]);
const samples = fixture.samples.map((sample, index) => {
  const [xPixel, yPixel] = points[index];
  const rgba = [...image.getPixel(xPixel, yPixel)];
  assert.deepEqual(rgba, sample.rgba, `${sample.id}: Chrome 픽셀이 기대한 색과 다릅니다.`);
  assert.deepEqual(hits[index], sample.topToBottom, `${sample.id}: Chrome의 겹침 순서가 다릅니다.`);
  return { fixtureId, sampleId: sample.id, xPixel, yPixel, expectedRgba: sample.rgba, rgba };
});
const measured = {
  chromium,
  fixtureSha256: digest(fixtureBytes),
  mobileSourceSha256: digest(scene.source),
  screenshotSha256: digest(png),
  dpr,
  viewport,
  nodes,
  hits,
  samples,
};
const pngFlag = process.argv.indexOf('--png');
if (pngFlag !== -1) await writeFile(process.argv[pngFlag + 1], png);
if (process.argv.includes('--write')) {
  await writeFile(referenceUrl, `${JSON.stringify(measured, null, 1)}\n`);
} else {
  assert.deepEqual(measured, JSON.parse(await readFile(referenceUrl)));
}
console.log(`Chrome/${chromium} · ${fixtureId} · 표본 ${samples.length}개 · 픽셀과 elementsFromPoint 일치`);
