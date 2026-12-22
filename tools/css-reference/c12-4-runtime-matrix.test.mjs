import assert from 'node:assert/strict';
import test from 'node:test';
import { buildC124RuntimeMatrix } from './build-c12-4-runtime-matrix.mjs';
import {
  reference, inheritedReference, suppressedReference, rootReference, semanticReference, flexOrderReference, flexLineReference, verifyDisplaySteps, verifyRootSteps, verifyMultipleHiddenInput, verifyMultipleHiddenLayout,
} from './compare-c12-4-multiple-hidden.mjs';

test('추가 표면 입력은 고정 행렬을 유지하며 Chrome에서 확인한 세 요소를 숨긴다', async () => {
  const matrix = await buildC124RuntimeMatrix();
  const extra = verifyMultipleHiddenInput(matrix);
  assert.equal(matrix.cases.some(({ id }) => id === extra.id), false);
  assert.equal(extra.source.match(/visibility:hidden/g).length, 3);
  assert.ok(extra.source.includes('refs["branch"].appendChild(element_hidden_third)'));
  assert.equal(reference.hit, 'purple');
  assert.deepEqual(reference.samples[0].rgba, extra.samples[0].rgba);
  const modified = structuredClone(matrix);
  modified.additionalSurfaceCases[0].source = extra.source.replace('visibility:hidden', 'visibility:visible');
  assert.throws(() => verifyMultipleHiddenInput(modified), /JavaScript/);
  extra.sha256 = matrix.inventory.sha256;
  assert.throws(() => verifyMultipleHiddenInput(matrix), /Chrome 입력/);
});

test('구조 요소의 이름, 입력 해시, 세 표본과 허용 상태를 확인한다', async () => {
  const matrix = await buildC124RuntimeMatrix();
  verifyMultipleHiddenInput(matrix);
  const item = matrix.additionalSurfaceCases[4];
  assert.deepEqual(item.nodeIds, ['main', 'section', 'header', 'article', 'nav', 'aside', 'footer']);
  assert.deepEqual(semanticReference.hits, [['article'], ['footer'], [], [], []]);
  for (const mutate of [
    (scene) => { scene.source = scene.source.replace('createElement("section")', 'createElement("div")'); },
    (scene) => { scene.sha256 = matrix.inventory.sha256; },
    (scene) => { scene.expected.kind = 'css-rejection'; },
    (scene) => { scene.transitions = ['']; },
    (scene) => scene.nodeIds.reverse(),
    (scene) => scene.samples.pop(),
    (scene) => { scene.samples[2].rgba[0] = 255; },
    (scene) => { scene.samples[1].xCssPx++; },
  ]) {
    const copy = structuredClone(matrix);
    mutate(copy.additionalSurfaceCases[4]);
    assert.throws(() => verifyMultipleHiddenInput(copy));
  }
});

test('일곱 구조 요소의 프레임과 명시적으로 표시한 두 자식의 순서를 검증한다', () => {
  const rects = [[0, 0, 320, 240], [10, 10, 235, 90], ...semanticReference.nodes.map(([, rect]) => rect)];
  const frames = rects.map(([x, y, width, height], i) =>
    `${i}:node=${i + 1},x=${x},y=${y},width=${width},height=${height}`);
  const line = 'SPINON_C124_MULTIPLE_HIDDEN run_id=semantic status=0 layout=ready frames=['
    + frames.join(';') + '] paint=[0:1,1:2,2:6,3:9]';
  const verify = (input) => verifyMultipleHiddenLayout(input, 'semantic', semanticReference);
  assert.equal(verify(line).frames.length, 9);
  for (const invalid of [
    line.replace('2:6,3:9', '2:9,3:6'), line.replace('2:6', '2:7'),
    line.replace('width=180', 'width=0'), line.replace('node=4', 'node=3'),
    line.replace('run_id=semantic', 'run_id=other'), line + '\n' + line,
  ]) assert.throws(() => verify(invalid));
});

test('겹친 Flex 장면의 다섯 묶음을 Chrome 순서대로 그렸는지 검증한다', async () => {
  const matrix = await buildC124RuntimeMatrix();
  verifyMultipleHiddenInput(matrix);
  assert.deepEqual(flexOrderReference.hits.map(([top]) => top),
    ['absolute-blue', 'fixed-blue', 'row-reverse-blue', 'column-reverse-blue', 'reverse-order-red']);
  const changed = structuredClone(matrix);
  changed.additionalSurfaceCases[5].source = changed.additionalSurfaceCases[5].source.replace('order:1', 'order:0');
  assert.throws(() => verifyMultipleHiddenInput(changed));
  const rects = [[0, 0, 320, 240], [10, 10, 235, 90], ...flexOrderReference.nodes.map(([, rect]) => rect)];
  const frames = rects.map(([x, y, width, height], i) =>
    `${i}:node=${i + 1},x=${x},y=${y},width=${width},height=${height}`).join(';');
  const order = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 16];
  const verify = (painted) => verifyMultipleHiddenLayout('SPINON_C124_MULTIPLE_HIDDEN run_id=flex status=0 '
    + `layout=ready frames=[${frames}] paint=[${painted.map((node, rank) => `${rank}:${node}`)}]`, 'flex', flexOrderReference);
  assert.equal(verify(order).painted.length, 17);
  // 묶음 하나라도 이전 규칙의 순서로 돌아가면 거부한다.
  for (const first of [3, 6, 9, 12, 15]) {
    const swapped = [...order];
    [swapped[first], swapped[first + 1]] = [swapped[first + 1], swapped[first]];
    assert.throws(() => verify(swapped));
  }
});

test('두 줄로 나뉜 Flex 장면의 다섯 묶음을 Chrome 순서대로 그렸는지 검증한다', async () => {
  const matrix = await buildC124RuntimeMatrix();
  assert.deepEqual(flexLineReference.hits.map(([top]) => top), [
    'row-wrap-orange', 'row-reverse-wrap-green', 'row-wrap-reverse-red',
    'row-reverse-wrap-reverse-blue', 'column-reverse-wrap-green',
  ]);
  const changed = structuredClone(matrix);
  changed.additionalSurfaceCases[6].source = changed.additionalSurfaceCases[6].source.replace('row wrap-reverse', 'row wrap');
  assert.throws(() => verifyMultipleHiddenInput(changed));
  const rects = [[0, 0, 320, 240], [10, 10, 235, 90], ...flexLineReference.nodes.map(([, rect]) => rect)];
  const frames = rects.map(([x, y, width, height], i) =>
    `${i}:node=${i + 1},x=${x},y=${y},width=${width},height=${height}`).join(';');
  const record = (groups) => `status=0 layout=ready frames=[${frames}] `
    + `paint=[${[1, 2, ...groups.flat()].map((node, rank) => `${rank}:${node}`)}]`;
  const read = (lines) => verifyMultipleHiddenLayout(
    lines.map((line) => `SPINON_C124_MULTIPLE_HIDDEN run_id=line ${line}`).join('\n'), 'line', flexLineReference);
  const verify = (groups) => read([record(groups)]);
  const group = (index, items) => [0, ...items].map((item) => 3 + index * 5 + item);
  const chrome = [[1, 2, 3, 4], [2, 1, 4, 3], [3, 4, 1, 2], [4, 3, 2, 1], [2, 1, 4, 3]];
  assert.equal(verify(chrome.map((items, index) => group(index, items))).painted.length, 27);
  // iOS가 나눠 적은 기록은 모두 순서대로 있을 때만 인정한다.
  const whole = record(chrome.map((items, index) => group(index, items)));
  const parts = [whole.slice(0, 700), whole.slice(700)].map((text, index) => `part=${index + 1}/2 ${text}`);
  assert.equal(read(parts).painted.length, 27);
  for (const invalid of [parts.slice(0, 1), parts.slice(1), parts.toReversed(), [...parts, parts[1]], [whole, whole]]) {
    assert.throws(() => read(invalid));
  }
  // 줄을 나누지 않고 항목 전체를 뒤집던 이전 규칙을 묶음마다 거부한다.
  for (const [index, items] of [[1, [4, 3, 2, 1]], [2, [1, 2, 3, 4]], [4, [4, 3, 2, 1]]]) {
    assert.throws(() => verify(chrome.map((order, i) => group(i, i === index ? items : order))));
  }
});

test('가시성 상속의 JavaScript, 장면 순서와 두 표본을 고정한다', async () => {
  const matrix = await buildC124RuntimeMatrix();
  const [, inherited] = matrix.additionalSurfaceCases;
  assert.equal(inherited.id, 'inherited-visibility');
  assert.deepEqual(inheritedReference.hits, [['restored', 'purple'], ['outside', 'restored', 'purple']]);
  assert.deepEqual(inheritedReference.controls.auto, ['restored', 'outside', 'purple']);
  for (const mutate of [
    ([, item]) => { item.source = item.source.replace('visibility:visible', 'visibility:hidden'); },
    ([, item]) => { item.sha256 = matrix.inventory.sha256; },
    ([, item]) => item.samples.pop(),
    ([, item]) => { item.samples[1].rgba[0] = 0; },
    ([, item]) => item.nodeIds.reverse(),
    (items) => items.reverse(), (items) => items.pop(), (items) => items.push(inherited),
  ]) {
    const changed = structuredClone(matrix);
    mutate(changed.additionalSurfaceCases);
    assert.throws(() => verifyMultipleHiddenInput(changed));
  }
});

test('보이는 자식이 쌓임 맥락을 탈출하거나 숨긴 조상이 그려지면 거부한다', () => {
  const rects = [[0, 0, 320, 240], [10, 10, 235, 90], ...inheritedReference.nodes.map(([, rect]) => rect)];
  const frames = rects.map(([x, y, width, height], i) =>
    `${i}:node=${i + 31},x=${x},y=${y},width=${width},height=${height}`);
  const log = 'SPINON_C124_MULTIPLE_HIDDEN run_id=test status=0 layout=ready frames=['
    + frames.join(';') + '] paint=[0:31,1:32,2:33,3:36,4:37]';
  const verify = (line) => verifyMultipleHiddenLayout(line, 'test', inheritedReference);
  assert.equal(verify(log).painted.length, 5);
  for (const invalid of [
    log.replace('3:36,4:37', '3:37,4:36'), log.replace('3:36', '3:34'),
    log.replace('3:36', '3:35'), log.replace(',4:37', ''), log.replace('x=100', 'x=99'),
  ]) assert.throws(() => verify(invalid));
});

test('숨긴 루트와 그리기 목록, 표시 리비전을 따로 검증한다', async () => {
  const matrix = await buildC124RuntimeMatrix();
  verifyMultipleHiddenInput(matrix);
  for (const change of [
    (item) => item.transitions.reverse(), (item) => item.transitions.pop(),
    (item) => { item.source += ' '; }, (item) => { item.sha256 = 'old'; },
    (item) => item.nodeIds.reverse(), (item) => { item.samples[0].xCssPx = 45; },
  ]) {
    const copy = structuredClone(matrix);
    change(copy.additionalSurfaceCases[3]);
    assert.throws(() => verifyMultipleHiddenInput(copy));
  }
  const lines = rootReference.phases.map(({ nodes }, step) => {
    const frames = nodes.map(([, [x, y, width, height]], i) =>
      `${i}:node=${i + 51},x=${x},y=${y},width=${width},height=${height}`);
    return `SPINON_C124_ROOT_STEP run_id=run step=${step} revision=${step + 11} `
      + 'layout_root=260x130 render_root=260x130 viewport=320x240 status=0 layout=ready '
      + `frames=[${frames.join(';')}] paint=[${['0:51,1:52,2:53,3:54', '', '0:53'][step]}]`;
  });
  const draw = 'SPINON_C124_ROOT_DRAW run_id=run revision=13 root=260x130 viewport=320x240 boxes=1';
  const log = [...lines, draw].join('\n');
  const verify = (value) => verifyRootSteps(value, 'run');
  assert.deepEqual(verify(log).map(({ painted }) => painted.length), [4, 0, 1]);
  for (const invalid of [
    log.replace('layout_root=260', 'layout_root=320'), log.replace('render_root=260', 'render_root=110'),
    log.replace('paint=[]', 'paint=[0:51]'), log.replace('paint=[0:53]', 'paint=[]'),
    log.replace('paint=[0:53]', 'paint=[0:54]'), log.replace('step=1', 'step=2'),
    log.replace('node=52', 'node=5'), log.replace('height=130', 'height=60'),
    log.replace('revision=13 root', 'revision=12 root'), log.replace(' root=260', ' root=110'),
    log.replace('boxes=1', 'boxes=0'), lines.join('\n'), [draw, ...lines].join('\n'),
    [log, draw].join('\n'), log.replace('DRAW run_id=run ', 'DRAW run_id=run-old '),
  ]) {
    assert.notEqual(invalid, log);
    assert.throws(() => verify(invalid));
  }
});

test('같은 노드의 표시 전환을 순서대로 확인하며 잔여 좌표와 그리기를 거부한다', async () => {
  const matrix = await buildC124RuntimeMatrix();
  verifyMultipleHiddenInput(matrix);
  const input = matrix.additionalSurfaceCases[2];
  assert.deepEqual(suppressedReference.phases[1].hits, [['shown'], ['next']]);
  assert.equal(input.transitions.length, 2);
  for (const mutate of [
    (item) => item.transitions.reverse(),
    (item) => item.transitions.pop(),
    (item) => { item.source = item.source.replace('display:none', 'display:block'); },
    (item) => { item.samples[0].rgba[0] = 0; },
    (item) => item.nodeIds.reverse(),
  ]) {
    const changed = structuredClone(matrix);
    mutate(changed.additionalSurfaceCases[2]);
    assert.throws(() => verifyMultipleHiddenInput(changed));
  }
  const lines = suppressedReference.phases.map(({ nodes }, step) => {
    const rects = [[0, 0, 320, 240], [10, 10, 235, 90], ...nodes.map(([, rect]) => rect)];
    const frames = rects.map(([x, y, width, height], i) =>
      `${i}:node=${i + 31},x=${x},y=${y},width=${width},height=${height}`);
    const paint = step === 1 ? '0:31,1:32,2:36,3:35' : '0:31,1:32,2:36';
    return `SPINON_C124_DISPLAY_STEP run_id=run step=${step} revision=${100 + step} `
      + `status=0 layout=ready frames=[${frames.join(';')}] paint=[${paint}]`;
  });
  const log = lines.join('\n');
  const verify = (text) => verifyDisplaySteps(text, 'run');
  assert.deepEqual(verify(log).map(({ painted }) => painted.length), [3, 4, 3]);
  for (const invalid of [
    log.replace('run_id=run ', 'run_id=run-stale '), log + '\n' + lines[0],
    log.replace('step=1', 'step=0'), log.replace('revision=101', 'revision=100'),
    log.replace('revision=102', 'revision=9'), log.replace('revision=102', 'revision=9007199254740992'),
    log.replace('node=34', 'node=74'), log.replace('node=33,x=0', 'node=33,x=10'),
    log.replace('2:36,3:35', '2:35,3:36'), log.replace('2:36]', '2:36,3:35]'),
    log.replace('layout=ready', 'layout=empty'), log.replace('status=0', 'status=-11'),
  ]) assert.throws(() => verify(invalid));
});

test('다중 숨김은 다른 실행, 누락·중복 프레임, 좌표 오류와 잘못 그린 노드를 거부한다', () => {
  const rects = [[0, 0, 320, 240], [10, 10, 235, 90], ...reference.nodes.map(([, rect]) => rect)];
  const frames = rects.map(([x, y, width, height], i) =>
    `${i}:node=${i + 31},x=${x},y=${y},width=${width},height=${height}`);
  const log = 'SPINON_C124_MULTIPLE_HIDDEN run_id=test status=0 layout=ready frames=['
    + frames.join(';') + '] paint=[0:31,1:32,2:33,3:36]';
  assert.equal(verifyMultipleHiddenLayout(log, 'test').frames.length, 7);
  for (const invalid of [
    log.replace('test', 'test-old'), log + '\n' + log, log.replace('ready', 'empty'),
    log.replace('status=0', 'status=-11'), log.replace(';' + frames[6], ''),
    log.replace('node=35', 'node=34'), log.replace('node=37,x=30', 'node=37,x=0'),
    log.replace('node=34,x=30', 'node=34,x=NaN'),
    log.replace('node=31,x=0', 'node=31,x=0x00'), log.replace('node=35,x=30', 'node=35,x=030'),
    log.replace('3:36', '3:37'), log.replace('3:36', '3:36,4:34'),
    log.replace('2:33,3:36', '2:36,3:33'),
  ]) assert.throws(() => verifyMultipleHiddenLayout(invalid, 'test'));
});

test('C12.4 Android matrix derives all pinned cases and nodes from the inventory', async () => {
  const matrix = await buildC124RuntimeMatrix();

  assert.equal(matrix.schema, 'spinon-css-c12-4-runtime-matrix/v1');
  assert.equal(matrix.inventory.path, 'tests/fixtures/css/c12/stacking-context-inventory.json');
  assert.match(matrix.inventory.sha256, /^[a-f0-9]{64}$/);
  assert.equal(matrix.summary.cases, 26);
  assert.equal(matrix.summary.nodes, 77);
  assert.equal(matrix.summary.expectedSupported, 22);
  assert.equal(matrix.summary.expectedRejected, 4);
  assert.equal(new Set(matrix.cases.map(({ id }) => id)).size, 26);
  assert.equal(matrix.cases.reduce((sum, item) => sum + item.nodeIds.length, 0), 77);
  assert.equal(matrix.cases.filter(({ expected }) => expected.kind === 'supported')
    .reduce((sum, item) => sum + item.samples.length, 0), 23);
});

test('C12.4 Android matrix keeps unsupported boundaries explicit and emits per-scene V8 sources', async () => {
  const matrix = await buildC124RuntimeMatrix();
  const byId = new Map(matrix.cases.map((fixtureCase) => [fixtureCase.id, fixtureCase]));

  assert.deepEqual(byId.get('display-none-visibility-hidden').expected, { kind: 'supported' });
  assert.deepEqual(byId.get('visibility-collapse-flex').expected,
    { kind: 'css-rejection', property: 'visibility', diagnostic: 'visibility' });
  assert.deepEqual(byId.get('absolute-owner-vs-opacity-context').expected,
    { kind: 'css-rejection', property: 'opacity', diagnostic: 'opacity' });
  assert.deepEqual(byId.get('top-layer-dialog').expected,
    { kind: 'api-rejection', api: 'showModal', diagnostic: 'showModal' });
  assert.deepEqual(byId.get('pseudo-element-paint').expected,
    { kind: 'css-rejection', property: 'pseudo-element', diagnostic: 'content' });
  assert.match(byId.get('cascade-layer-and-inline').source, /@layer c124-base/);
  assert.match(byId.get('registered-property-z-index').source, /@property --c124-registered-z/);
  assert.doesNotMatch(byId.get('custom-property-z-index').source, /\.c124-var-transform/);
  assert.match(byId.get('pseudo-element-paint').source, /::before/);
  assert.match(byId.get('top-layer-dialog').source, /showModal\(\)/);
  assert.match(byId.get('display-none-visibility-hidden').source,
    /globalThis\.spinonC124MatrixNodeRefs = refs/);
  assert.deepEqual(byId.get('root-negative-flow').samples[0], {
    id: 'negative-under-flow',
    xCssPx: 75,
    yCssPx: 45,
    rgba: [229, 72, 77, 255],
  });
});
