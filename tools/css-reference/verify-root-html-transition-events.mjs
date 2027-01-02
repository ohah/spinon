// 전환을 실제 시간으로 흘려보내며 문서가 받은 이벤트의 순서와 내용을 기록한다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { cssSession } from './agent-session.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';

const name = 'root-html-transition-events';
const input = read('tests/fixtures/css/c24/' + name + '.json');
const cases = JSON.parse(input);
const referencePath = 'tests/fixtures/css/references/' + name + '.json';
const types = ['transitionrun', 'transitionstart', 'transitionend', 'transitioncancel'];

async function run(test, types) {
  document.head.replaceChildren(Object.assign(document.createElement('style'), {
    textContent: 'body{margin:0}' + test.css,
  }));
  document.body.innerHTML = test.body;
  const frame = () => new Promise(requestAnimationFrame);
  const rows = [];
  let step = -1;
  const seen = new WeakSet();
  // 분리된 요소의 이벤트는 문서까지 올라오지 않으므로 요소에서도 듣는다.
  const record = event => {
    if (seen.has(event)) return;
    seen.add(event);
    const flags = [event.isTrusted, event.bubbles, event.cancelable, event.composed].map(Number).join('');
    rows.push([step, event.target.id + event.pseudoElement, event.type, event.propertyName,
      Math.round(event.elapsedTime * 1e4) / 1e4, flags, event.target.isConnected]);
  };
  const listen = target => types.forEach(type => target.addEventListener(type, record));
  const tracked = Array.from(document.querySelectorAll('[id]'));
  tracked.forEach(listen);
  listen(document);
  await frame();
  await frame();
  const start = performance.now();
  for (const [index, { at, set = [], add = [], remove = [] }] of test.steps.entries()) {
    while (performance.now() - start < at) await frame();
    step = index;
    for (const [id, attribute, value] of set) document.getElementById(id).setAttribute(attribute, value);
    for (const [parent, id] of add) {
      const child = Object.assign(document.createElement('div'), { id });
      listen(child);
      document.getElementById(parent).append(child);
    }
    for (const id of remove) document.getElementById(id).remove();
  }
  while (performance.now() - start < test.end) await frame();
  await frame();
  types.forEach(type => document.removeEventListener(type, record));
  return rows;
}

// 생성자와 프로퍼티의 모양이다. 앱 런타임의 검사도 같은 식을 실행한다.
const shapes = JSON.parse(read('tests/fixtures/css/c24/transition-event-shapes.json'));
const shape = source => { try { return String((0, eval)(source)); } catch (error) { return error.name; } };

// 중간에 멈춘 시각은 실제 프레임에 따라 달라진다. 취소와 되돌리기의 경과 시간만 여유를 둔다.
// 한 프레임에 함께 시작하거나 취소한 전환끼리의 순서는 Chrome의 내부 해시를 따르므로 전환마다 나누어 비교한다.
function compare(actual, expected, label) {
  const ends = rows => rows.filter(row => row[2] === 'transitionend');
  const byTransition = rows => Object.groupBy(rows, row => row[1] + ' ' + row[3]);
  const plain = row => row.toSpliced(4, 1);
  assert.deepEqual(ends(actual).map(plain), ends(expected).map(plain), label);
  const [left, right] = [actual, expected].map(byTransition);
  assert.deepEqual(Object.keys(left).sort(), Object.keys(right).sort(), label);
  for (const [key, rows] of Object.entries(left)) {
    assert.deepEqual(rows.map(plain), right[key].map(plain), label);
    for (const [index, row] of rows.entries()) {
      const tolerance = row[2] === 'transitioncancel' ? 0.06 : 0.0001;
      assert.ok(Math.abs(row[4] - right[key][index][4]) <= tolerance, label + ' ' + JSON.stringify([row, right[key][index]]));
    }
  }
}

// 소켓 경로의 길이 제한 때문에 세션 이름을 줄인다.
await cssSession('transition-events', dir => {
  const page = join(dir, 'page.html');
  writeFileSync(page, '<!doctype html><html lang="ko"><meta charset="utf-8"><title>전환 이벤트</title><body></body></html>');
  return ['--allow-file-access', 'open', pathToFileURL(page).href];
}, async call => {
  await call('set', 'viewport', '360', '640');
  const agent = JSON.parse(await call('eval', 'navigator.userAgent')).match(/Chrome\/\d+/)[0];
  assert.equal(agent, 'Chrome/159');
  const results = {};
  for (const test of cases) {
    results[test.name] = JSON.parse(await call('eval', '(' + run.toString() + ')(' + JSON.stringify(test) + ',' + JSON.stringify(types) + ')'));
  }
  const idl = JSON.parse(await call('eval', JSON.stringify(shapes) + '.map(' + shape.toString() + ')'));
  const reference = { agent, inputSha256: sha(input), viewport: [360, 640], idl, results };
  if (process.argv.includes('--print')) {
    console.log(JSON.stringify(reference));
    return;
  }
  const { results: expected, ...header } = JSON.parse(read(referencePath));
  const { results: actual, ...current } = reference;
  assert.deepEqual(current, header);
  assert.deepEqual(Object.keys(actual), Object.keys(expected));
  for (const test of cases) compare(actual[test.name], expected[test.name], test.name);
  console.log(agent, '전환 이벤트 ' + cases.length + '가지의 순서와 내용 일치');
}, { timeout: 30_000, maxBuffer: 1024 * 1024 });
