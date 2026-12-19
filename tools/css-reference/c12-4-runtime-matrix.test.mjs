import assert from 'node:assert/strict';
import test from 'node:test';
import { buildC124RuntimeMatrix } from './build-c12-4-runtime-matrix.mjs';
import {
  reference, inheritedReference, suppressedReference, verifyDisplaySteps, verifyMultipleHiddenInput, verifyMultipleHiddenLayout,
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
