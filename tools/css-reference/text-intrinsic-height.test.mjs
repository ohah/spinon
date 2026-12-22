import assert from 'node:assert/strict';
import { test } from 'node:test';
import { read, sha } from './flex-grid-width-checks.mjs';
import { checkTextWidths } from './intrinsic-width-checks.mjs';

const fixture = 'tests/fixtures/css/c14/text-intrinsic-height';
const reference = 'tests/fixtures/css/references/text-intrinsic-height';
const chrome = JSON.parse(read(reference + '.json'));

test('내재 높이의 입력, 늘림 정렬과 Chrome 기준의 대응', () => {
  assert.equal(sha(read(fixture + '.html')), chrome.inputSha256);
  assert.equal(sha(read(fixture + '-update.js')), chrome.updateSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/Ahem.ttf')), chrome.fontSha256);
  assert.equal(sha(read('tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf')), chrome.koreanSha256);
  assert.deepEqual(chrome.viewport, [360, 780, 1]);
  assert.match(chrome.agent, /Chrome\/159\./);
  assert.deepEqual(chrome.initial[1].box, [16, 16, 68, 84]);
  assert.deepEqual(chrome.changed[1].box, [16, 16, 164, 36]);
  for (const scene of [chrome.initial, chrome.changed]) {
    assert.equal(scene.length, 26);
    assert.deepEqual([8, 9, 11, 12].map(i => scene[i].box[3]), [36, 72, 72, 72]);
    assert.equal(scene[8].lines.length, 1);
    assert.equal(scene[11].lines.length, 1);
  }
  assert.equal(chrome.initial[25].box[1] - chrome.changed[25].box[1], 48);
  const samples = JSON.parse(read(reference + '-cases.json'));
  const keys = new Set();
  const limits = new Map();
  const keywords = ['auto', 'min-content', 'max-content', 'fit-content'];
  const markupSet = new Set();
  for (const { tag, layout, parent, markup, width, style, container, box, lines } of samples) {
    assert.ok(['div', 'button'].includes(tag));
    assert.equal(box.length, 2);
    assert.ok(box.every(n => Number.isFinite(n) && n > 0));
    assert.ok(lines.length > 0 && lines.every(([left, width]) => left === 10 && width > 0));
    if (container !== undefined) {
      const height = style.split(';').at(-1);
      assert.ok(keywords.slice(1).some(value => height === 'height:' + value));
      assert.equal(parent, 200);
      assert.equal(width, 'auto');
      assert.equal(markup, 'HHH HH HH');
      const id = tag + '/' + height;
      const group = limits.get(id) ?? new Map();
      group.set([layout, style.slice(0, -height.length - 1), container].join('/'), {box, lines});
      limits.set(id, group);
    } else {
      assert.ok(['flex', 'column', 'stretch', 'column-reverse', 'row-reverse', 'block'].includes(layout));
      assert.ok([52, 94, 136, 214].includes(parent));
      assert.ok(keywords.includes(width));
      assert.ok(keywords.some(value => style === 'height:' + value));
      markupSet.add(markup);
      keys.add([tag, layout, parent, markup, width, style].join('/'));
    }
  }
  assert.equal(markupSet.size, 2);
  assert.ok(markupSet.has('HHH HH HH'));
  assert.ok([...markupSet].some(content => content.includes('font-size:12px')));
  assert.equal(keys.size, 1536);
  assert.equal(samples.length, 1632);
  assert.equal(limits.size, 6);
  for (const group of limits.values()) {
    assert.equal(group.size, 16);
    assert.deepEqual(group, limits.values().next().value);
    assert.deepEqual(group.get('block/width:50%/').box, [100, 60]);
    assert.deepEqual(group.get('block/width:calc(50% + 4px)/').box, [104, 60]);
    assert.deepEqual(group.get('column/width:84px/height:42px').box, [84, 84]);
    assert.deepEqual(group.get('column/width:84px;min-height:0/height:42px').box, [84, 42]);
    const capped = group.get('block/width:84px;max-height:48px/');
    assert.deepEqual(capped.box, [84, 48]);
    assert.equal(capped.lines.length, 3);
  }
});

checkTextWidths({ name: 'text-intrinsic-height', chrome, mixed: false, stretch: true });
