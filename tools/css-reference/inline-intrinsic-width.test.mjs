import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkTextWidths } from './intrinsic-width-checks.mjs';

const fixture = 'tests/fixtures/css/c14/inline-intrinsic-width';
const reference = 'tests/fixtures/css/references/inline-intrinsic-width';
const chrome = JSON.parse(read(reference + '.json'));

test('인라인 문단의 고정 글꼴, 입력, 너비 조건과 Chrome 기준의 대응', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.deepEqual(chrome.viewport, [360, 780, 1]);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.deepEqual(chrome.initial[1].box, [16, 16, 108, 37]);
  assert.deepEqual(chrome.changed[1].box, [16, 16, 124, 37]);
  const samples = JSON.parse(read(reference + '-cases.json'));
  const keys = new Set();
  const content = new Set();
  for (const { tag, layout, parent, markup, width, box, lines } of samples) {
    assert.ok(['div', 'button'].includes(tag));
    assert.ok(['flex', 'column', 'stretch', 'column-reverse', 'row-reverse', 'block'].includes(layout));
    assert.ok([52, 94, 136, 214].includes(parent));
    assert.ok(['auto', 'min-content', 'max-content', 'fit-content'].includes(width));
    assert.ok(markup.includes('<') && markup.includes('H'));
    content.add(markup);
    assert.equal(box.length, 2);
    assert.ok(lines.length > 0);
    assert.ok(lines.every(([left, width]) => left === 10 && width > 0));
    keys.add([tag, layout, parent, markup, width].join('/'));
  }
  assert.equal(content.size, 8);
  assert.equal(keys.size, 1536);
  assert.equal(samples.length, keys.size);
});

checkTextWidths({ name: 'inline-intrinsic-width', chrome, mixed: true });
