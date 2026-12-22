import assert from 'node:assert/strict';
import test from 'node:test';

import {
  C124_IOS_PIXEL_CASES,
  compareC124IOSMetalPixelLogs,
  verifyC124MetalSequence,
} from './compare-c12-4-ios-metal-surface-pixels.mjs';

const runID = 'run-review-001';

test('Metal 표본은 같은 실행의 장면 준비와 요청 뒤에만 인정한다', () => {
  const item = C124_IOS_PIXEL_CASES[0];
  const identity = ' run_id=' + runID + ' case=' + item.caseID;
  const fixture = 'SPINON_C124_METAL_FIXTURE' + identity
    + ' status=0 layout=ready boxes=10 document_revision=53';
  const request = 'SPINON_C124_METAL_PIXEL_REQUESTED' + identity;
  const pixel = record(item);
  const verify = (...lines) => verifyC124MetalSequence(lines.join('\n'), runID, item.caseID);
  verify(fixture, request, pixel);
  verify(fixture, request, request, pixel);
  for (const invalid of [
    [request, pixel], [request, fixture, pixel], [fixture, pixel],
    [fixture, fixture, request, pixel], [fixture, request, pixel, pixel],
    [fixture, request, pixel, request],
  ]) assert.throws(() => verify(...invalid), /순서/);
  for (const invalid of [
    fixture.replace(runID, runID + '-old'), fixture.replace(item.caseID, 'other'),
    fixture.replace('ready', 'empty'), fixture.replace('boxes=10', 'boxes=0'),
    fixture.replace('status=0', 'status=-12'), fixture.replace('revision=53', 'revision=0'),
  ]) assert.throws(() => verify(invalid, request, pixel), /순서|장면|레이아웃|리비전/);
});

function record(caseDefinition, overrides = {}) {
  const scale = 3;
  const values = {
    status: 'ok',
    run_id: runID,
    case: caseDefinition.caseID,
    direction: caseDefinition.direction,
    blue_order: caseDefinition.blueOrder,
    red_order: caseDefinition.redOrder,
    css_x: caseDefinition.cssX,
    css_y: caseDefinition.cssY,
    scale,
    pixel_x: Math.floor((caseDefinition.cssX + 0.5) * scale),
    pixel_y: Math.floor((caseDefinition.cssY + 0.5) * scale),
    rgba: caseDefinition.rgba,
    expected: caseDefinition.rgba,
    surface: '960x720',
    renderer: 'metal-surface',
    ...overrides,
  };
  return `SPINON_C124_METAL_PIXEL ${Object.entries(values)
    .map(([key, value]) => `${key}=${value}`).join(' ')}`;
}

function validLog() {
  return C124_IOS_PIXEL_CASES.map((item) => record(item)).join('\n');
}

test('고정된 iOS Metal surface 24개 표본을 비교한다', () => {
  const result = compareC124IOSMetalPixelLogs(validLog(), { runID });
  assert.equal(result.result, 'passed');
  assert.equal(result.comparisonCount, 24);
  assert.deepEqual(result.cases.slice(14).map(({ caseID, cssSample, rgba }) => [caseID, cssSample, rgba]), [
    ['flex-order-surface-0', [35, 52], '#2866f6ff'],
    ['flex-order-surface-1', [81, 52], '#2866f6ff'],
    ['flex-order-surface-2', [127, 52], '#2866f6ff'],
    ['flex-order-surface-3', [173, 52], '#2866f6ff'],
    ['flex-order-surface-4', [219, 52], '#e5484dff'],
    ['flex-line-surface-0', [35, 52], '#f5a623ff'],
    ['flex-line-surface-1', [81, 52], '#28a745ff'],
    ['flex-line-surface-2', [127, 52], '#e5484dff'],
    ['flex-line-surface-3', [173, 52], '#2866f6ff'],
    ['flex-line-surface-4', [219, 52], '#28a745ff'],
  ]);
  assert.equal(result.cases[13].caseID, 'semantic-visibility');
  assert.equal(result.cases[13].rgba, '#16a085ff');
  assert.equal(result.cases[12].caseID, 'root-visibility');
  assert.equal(result.cases[12].rgba, '#cc3377ff');
  assert.equal(result.cases[11].caseID, 'suppressed-visibility');
  assert.equal(result.cases[11].rgba, '#ff8800ff');
  assert.equal(result.cases[10].caseID, 'inherited-visibility');
  assert.equal(result.cases[10].rgba, '#00bbaaff');
  assert.equal(result.cases[6].cssSample[1], 175);
  assert.equal(result.cases[9].caseID, 'multiple-hidden-leaves');
  assert.equal(result.cases[9].rgba, '#8040c0ff');
  assert.deepEqual(result.cases[8], {
    caseID: 'display-none-visibility-hidden',
    direction: 'matrix',
    blueOrder: -1,
    redOrder: -1,
    cssSample: [75, 45],
    physicalPixel: [226, 136],
    rgba: '#28a745ff',
    scale: 3,
    surface: [960, 720],
    renderer: 'metal-surface',
  });
});

test('누락 case를 거부한다', () => {
  assert.throws(() => compareC124IOSMetalPixelLogs(
    C124_IOS_PIXEL_CASES.slice(1).map((item) => record(item)).join('\n'), { runID },
  ), /고정 case별 결과 24개/);
});

test('중복 case를 거부한다', () => {
  const lines = C124_IOS_PIXEL_CASES.map((item) => record(item));
  lines[1] = lines[0];
  assert.throws(() => compareC124IOSMetalPixelLogs(lines.join('\n'), { runID }), /중복 case/);
});

test('잘못된 run ID를 거부한다', () => {
  const lines = C124_IOS_PIXEL_CASES.map((item) => record(item, { run_id: 'old-run' }));
  assert.throws(() => compareC124IOSMetalPixelLogs(lines.join('\n'), { runID }), /고정 case별 결과 24개/);
});

test('pixel color mutation을 거부한다', () => {
  const lines = C124_IOS_PIXEL_CASES.map((item, index) => record(
    item, index === 0 ? { rgba: '#000000ff' } : {},
  ));
  assert.throws(() => compareC124IOSMetalPixelLogs(lines.join('\n'), { runID }), /실제 RGBA/);
});

test('좌표 뒤바꿈을 거부한다', () => {
  const lines = C124_IOS_PIXEL_CASES.map((item, index) => record(
    item, index === 0 ? { pixel_x: 466, pixel_y: 211 } : {},
  ));
  assert.throws(() => compareC124IOSMetalPixelLogs(lines.join('\n'), { runID }), /물리 pixel x/);
});

test('offscreen texture 결과를 거부한다', () => {
  const lines = C124_IOS_PIXEL_CASES.map((item, index) => record(
    item, index === 0 ? { renderer: 'offscreen-texture' } : {},
  ));
  assert.throws(() => compareC124IOSMetalPixelLogs(lines.join('\n'), { runID }), /offscreen/);
});

test('실패 상태 marker가 섞인 실행을 거부한다', () => {
  const lines = C124_IOS_PIXEL_CASES.map((item) => record(item));
  lines[0] = lines[0].replace('status=ok', 'status=error');
  assert.throws(() => compareC124IOSMetalPixelLogs(lines.join('\n'), { runID }), /실패 표본/);
});

test('matrix 표본의 RGBA와 case 식별자가 바뀌면 거부한다', () => {
  const stale = C124_IOS_PIXEL_CASES.map((item) => record(item,
    item.caseID === 'multiple-hidden-leaves' ? { rgba: '#28a745ff' } : {}));
  assert.throws(() => compareC124IOSMetalPixelLogs(stale.join('\n'), { runID }), /실제 RGBA/);
  const lines = C124_IOS_PIXEL_CASES.map((item, index) => record(
    item,
    index === 8
      ? { case: 'display-none-visibility-hidden-copy' }
      : {},
  ));
  assert.throws(() => compareC124IOSMetalPixelLogs(lines.join('\n'), { runID }), /고정 case별 결과 24개/);

  const wrongColor = C124_IOS_PIXEL_CASES.map((item, index) => record(
    item,
    index === 8 ? { rgba: '#e5484dff' } : {},
  ));
  assert.throws(() => compareC124IOSMetalPixelLogs(wrongColor.join('\n'), { runID }), /실제 RGBA/);
});
