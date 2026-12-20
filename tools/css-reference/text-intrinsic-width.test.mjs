import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkTextWidths } from './intrinsic-width-checks.mjs';

const fixture = 'tests/fixtures/css/c14/text-intrinsic-width';
const reference = 'tests/fixtures/css/references/text-intrinsic-width';
const chrome = JSON.parse(read(reference + '.json'));

test('고정 글꼴, 입력, 너비 조건과 Chrome 기준의 대응', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.deepEqual(chrome.viewport, [360, 780, 1]);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.deepEqual(chrome.initial[1].box, [16, 16, 68, 84]);
  assert.deepEqual(chrome.changed[1].box, [16, 16, 164, 36]);
  const samples = JSON.parse(read(reference + '-cases.json'));
  const keys = new Set();
  for (const { tag, layout, parent, style, width, box, lines } of samples) {
    assert.ok(['div', 'button'].includes(tag));
    assert.ok(['flex', 'column', 'stretch', 'column-reverse', 'row-reverse', 'block'].includes(layout));
    assert.ok([52, 94, 136, 214].includes(parent));
    assert.ok(['auto', 'min-content', 'max-content', 'fit-content'].includes(width));
    assert.ok(['', 'white-space:nowrap', 'box-sizing:content-box', 'padding:0;border:0',
      'max-width:112px', 'min-width:106px', 'font-size:12px', 'word-break:break-all'].includes(style));
    assert.equal(box.length, 2);
    assert.ok(lines.length > 0);
    assert.equal(box[1], lines.length * 24 + (style === 'padding:0;border:0' ? 0 : 12));
    keys.add([tag, layout, parent, style, width].join('/'));
  }
  assert.equal(keys.size, 1536);
  assert.equal(samples.length, keys.size);
});

checkTextWidths({ name: 'text-intrinsic-width', chrome, mixed: false });
