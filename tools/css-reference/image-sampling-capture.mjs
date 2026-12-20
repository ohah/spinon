import assert from 'node:assert/strict';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';

const input = read('tests/fixtures/css/c18/image-sampling.html');
const script = read('examples/bootstrap/root-app.js');

// 같은 HTML을 열고 초기화 스크립트 뒤에 변경 코드를 붙인 두 빌드를 비교한다.
export function samplingCapture(platform, state, proof, update) {
  const path = state + '/' + platform;
  const report = JSON.parse(proof(path + '.json'));
  const bytes = proof(path + '.png');
  const android = platform === 'android';
  const changed = state === 'changed';
  const revision = changed ? 3 : 2;
  assert.equal(sha(input), report.inputSha256);
  assert.equal(sha(bytes), report.captureSha256);
  assert.equal(sha(changed ? Buffer.concat([script, Buffer.from('\n'), update]) : script), report.sourceSha256);
  for (const key of ['installedSha256', 'bundleSha256']) assert.match(report[key], /^[a-f0-9]{64}$/);
  assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
  assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
  assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=28 /);
  assert.match(report.draw, /status=0 presented boxes=28 .*runtime_image_count=18 image_draw_count=18 runtime_text_count=1 glyph_batch_draw_count=1\b/);
  const token = key => report.boot.split(' ').find(t => t.startsWith(key + '='));
  for (const key of ['generation', 'document_revision', 'environment_revision']) {
    const value = token(key);
    assert.ok(value && report.draw.split(' ').includes(value), key);
  }
  assert.equal(token('document_revision'), 'document_revision=' + revision);
  assert.ok(report.draw.split(' ').includes('render_tree_revision=' + revision));
  assert.equal(report.scale, android ? 2.625 : 3);
  assert.deepEqual(report.origin, android ? [0, 128] : [0, 186]);
  const image = decodeRgbaPng(bytes);
  assert.deepEqual(report.screen, [image.width, image.height]);
  assert.deepEqual(report.screen, android ? [1080, 2400] : [1206, 2622]);
  return { image, scale: report.scale, top: report.origin[1], bundle: report.bundleSha256 };
}
