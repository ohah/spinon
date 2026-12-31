import assert from 'node:assert/strict';
import { pinnedSession } from './pinned-session.mjs';
import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const root = fileURLToPath(new URL('../..', import.meta.url));
const fixturePath = 'tests/fixtures/css/c18/image-alpha-source-over-c18-2.html';
const pngPath = 'tests/fixtures/resources/c18-2-alpha-source-over.png';
const screenshotRelative = 'spec/internal/evidence/c18-2-alpha-precomparison-2026-10-16/chrome155.png';
const observationRelative = 'spec/internal/evidence/c18-2-alpha-precomparison-2026-10-16/chrome155-observation.json';
const viewport = { width: 80, height: 40, deviceScaleFactor: 1 };
const samplePoints = [
  { id: 'background-anchor', x: 2, y: 2 },
  { id: 'transparent-interior', x: 12, y: 20 },
  { id: 'transparent-right-edge', x: 15, y: 20 },
  { id: 'partial-left-edge', x: 16, y: 20 },
  { id: 'partial-interior', x: 20, y: 20 },
  { id: 'partial-right-edge', x: 23, y: 20 },
  { id: 'opaque-left-edge', x: 24, y: 20 },
  { id: 'opaque-interior', x: 28, y: 20 },
  { id: 'opaque-right-edge', x: 31, y: 20 },
  { id: 'after-image-anchor', x: 34, y: 20 },
];

function sha256(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}

await pinnedSession('c18-2-alpha', viewport, { exactBuild: false }, async ({
  call, evaluate, browser: browserInfo, toolVersion,
}) => {
  await call('open', pathToFileURL(path.join(root, fixturePath)).href);
  await call('wait', '--load', 'networkidle');
  const screenshotPath = path.join(root, screenshotRelative);
  const observationPath = path.join(root, observationRelative);
  await mkdir(path.dirname(screenshotPath), { recursive: true });
  const page = await evaluate('JSON.stringify(window.read_c18_2_oracle())');
  const screenshotBytes = Buffer.from(await call('screenshot', screenshotPath));
  const screenshotFile = await readFile(screenshotPath);
  const screenshotPng = decodeRgbaPng(screenshotFile);
  const imageBytes = await readFile(path.join(root, pngPath));
  const fixtureBytes = await readFile(path.join(root, fixturePath));
  assert.deepEqual(page.viewport, { width: viewport.width, height: viewport.height, dpr: viewport.deviceScaleFactor });
  assert.equal(page.image.loaded, true);
  assert.deepEqual(page.image.natural, { width: 24, height: 16 });
  assert.deepEqual(page.image.frame, { x: 8, y: 12, width: 24, height: 16 });
  assert.equal(screenshotPng.width, viewport.width);
  assert.equal(screenshotPng.height, viewport.height);
  assert.ok(screenshotBytes.length > 0);

  const samples = samplePoints.map((sample) => ({
    ...sample,
    rgba: screenshotPng.getPixel(sample.x, sample.y),
  }));
  const observation = {
    schemaVersion: 1,
    browser: {
      product: browserInfo.Browser,
      revision: browserInfo['WebKit-Version'],
      platform: process.platform,
      userAgent: page.browser,
      captureTool: { name: 'agent-browser', version: toolVersion },
    },
    fixture: {
      path: fixturePath,
      sha256: sha256(fixtureBytes),
      imagePath: pngPath,
      imageSha256: sha256(imageBytes),
    },
    viewport,
    image: page.image,
    samples,
    screenshot: {
      path: path.basename(screenshotRelative),
      dimensions: [screenshotPng.width, screenshotPng.height],
      sha256: sha256(screenshotFile),
    },
  };
  await writeFile(observationPath, `${JSON.stringify(observation, null, 2)}\n`);
  process.stdout.write(`${JSON.stringify({ observation: observationRelative, screenshot: screenshotRelative, sha256: sha256(screenshotFile), samples }, null, 2)}\n`);
});
