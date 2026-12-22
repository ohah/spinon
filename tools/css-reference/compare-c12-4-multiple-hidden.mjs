import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

export const reference = JSON.parse(readFileSync(
  new URL('../../tests/fixtures/css/references/c12-4-multiple-hidden-leaves.json', import.meta.url), 'utf8',
));

export const inheritedReference = JSON.parse(readFileSync(
  new URL('../../tests/fixtures/css/references/c12-4-inherited-visibility.json', import.meta.url), 'utf8',
));

export const suppressedReference = JSON.parse(readFileSync(
  new URL('../../tests/fixtures/css/references/c12-4-suppressed-visibility.json', import.meta.url), 'utf8',
));

export const rootReference = JSON.parse(readFileSync(
  new URL('../../tests/fixtures/css/references/c12-4-root-visibility.json', import.meta.url), 'utf8',
));

export const semanticReference = JSON.parse(readFileSync(
  new URL('../../tests/fixtures/css/references/c12-4-semantic-visibility.json', import.meta.url), 'utf8',
));

export const flexOrderReference = JSON.parse(readFileSync(
  new URL('../../tests/fixtures/css/references/c12-4-flex-order-surface.json', import.meta.url), 'utf8',
));

export const flexLineReference = JSON.parse(readFileSync(
  new URL('../../tests/fixtures/css/references/c12-4-flex-line-surface.json', import.meta.url), 'utf8',
));

export function verifyMultipleHiddenInput(matrix) {
  const [extra, inherited, suppressed, root, semantic, flexOrder, flexLine] = matrix.additionalSurfaceCases;
  assert.equal(matrix.additionalSurfaceCases.length, 7);
  assert.equal(suppressed.id, 'suppressed-visibility');
  assert.equal(suppressed.sha256, suppressedReference.fixtureSha256);
  const digest = (value) => createHash('sha256').update(value).digest('hex');
  for (const [item, id, expected] of [
    [semantic, 'semantic-visibility', semanticReference],
    [flexOrder, 'flex-order-surface', flexOrderReference],
    [flexLine, 'flex-line-surface', flexLineReference],
  ]) {
    assert.equal(item.id, id);
    assert.equal(item.sha256, expected.fixtureSha256);
    assert.equal(digest(item.source), expected.mobileSourceSha256);
    assert.equal(item.transitions, undefined);
    assert.deepEqual(item.expected, { kind: 'supported' });
    assert.deepEqual(item.nodeIds, expected.nodes.map(([nodeId]) => nodeId));
    assert.deepEqual(item.samples, expected.samples.map(({ sampleId, xPixel, yPixel, rgba }) => ({
      id: sampleId, xCssPx: xPixel - matrix.stage.x, yCssPx: yPixel - matrix.stage.y, rgba,
    })));
  }
  assert.equal(root.id, 'root-visibility');
  assert.equal(root.sha256, rootReference.fixtureSha256);
  assert.equal(digest(root.source), rootReference.mobileSourceSha256);
  assert.deepEqual(root.transitions.map(digest), rootReference.transitionSha256);
  assert.deepEqual(root.nodeIds, rootReference.phases[0].nodes.slice(2).map(([id]) => id));
  assert.deepEqual(root.samples, [
    { id: 'visible-child', xCssPx: 65, yCssPx: 35, rgba: rootReference.phases[2].rgba[0] },
  ]);
  assert.equal(digest(suppressed.source), suppressedReference.mobileSourceSha256);
  assert.deepEqual(suppressed.transitions.map(digest), suppressedReference.transitionSha256);
  assert.deepEqual(suppressed.nodeIds, suppressedReference.phases[0].nodes.map(([id]) => id));
  assert.deepEqual(suppressed.samples, [
    { id: 'following-block', xCssPx: 65, yCssPx: 35, rgba: [255, 136, 0, 255] },
  ]);
  assert.equal(extra.id, 'multiple-hidden-leaves');
  assert.equal(inherited.id, 'inherited-visibility');
  assert.equal(inherited.sha256, inheritedReference.fixtureSha256, '가시성 상속 입력이 Chrome과 다릅니다.');
  assert.equal(createHash('sha256').update(inherited.source).digest('hex'), inheritedReference.mobileSourceSha256,
    '가시성 상속 JavaScript가 검증한 입력과 다릅니다.');
  assert.deepEqual(inherited.nodeIds, inheritedReference.nodes.map(([id]) => id));
  assert.deepEqual(inherited.samples, inheritedReference.samples.map(({ sampleId, xPixel, yPixel, rgba }) => ({
    id: sampleId, xCssPx: xPixel - matrix.stage.x, yCssPx: yPixel - matrix.stage.y, rgba,
  })));
  assert.equal(extra.sha256, reference.fixtureSha256, '추가 장면이 Chrome 입력과 다릅니다.');
  assert.equal(createHash('sha256').update(extra.source).digest('hex'), reference.mobileSourceSha256,
    '모바일에서 실행할 JavaScript가 검증한 입력과 다릅니다.');
  assert.deepEqual(extra.nodeIds, reference.nodes.map(([id]) => id));
  assert.deepEqual(matrix.stage, { x: 10, y: 10, width: 235, height: 90 });
  assert.deepEqual(extra.samples, [
    { id: 'purple-under-three', xCssPx: 65, yCssPx: 35, rgba: [128, 64, 192, 255] },
  ]);
  return extra;
}

export function verifyMultipleHiddenLayout(log, runID, expected = reference) {
  const orders = new Map([
    [reference, [0, 1, 2, 5]],
    [inheritedReference, [0, 1, 2, 5, 6]],
    [semanticReference, [0, 1, 5, 8]],
    [flexOrderReference, overlapOrder(flexOrderReference)],
    [flexLineReference, overlapOrder(flexLineReference)],
  ]);
  assert.ok(orders.has(expected));
  const marker = 'SPINON_C124_MULTIPLE_HIDDEN run_id=' + runID + ' ';
  const lines = log.split(/\r?\n/).filter((line) => line.includes(marker))
    .map((line) => line.slice(line.indexOf(marker) + marker.length));
  return verifyFrameRecord(joinParts(lines), stageRects(expected.nodes), orders.get(expected));
}

export function verifyDisplaySteps(log, runID) {
  return verifySteps(log, runID, 'DISPLAY_STEP');
}

export function verifyRootSteps(log, runID) {
  const steps = verifySteps(log, runID, 'ROOT_STEP');
  const marker = 'SPINON_C124_ROOT_DRAW run_id=' + runID + ' ';
  const lines = log.split(/\r?\n/).filter((line) => line.includes(marker));
  assert.equal(lines.length, 1, '표시된 루트 크기 보고가 한 개여야 합니다.');
  assert.ok(log.indexOf(marker) > log.lastIndexOf('SPINON_C124_ROOT_STEP run_id=' + runID + ' '));
  const draw = lines[0].slice(lines[0].indexOf(marker) + marker.length).trim();
  assert.equal(draw, 'revision=' + steps[2].revision + ' root=260x130 viewport=320x240 boxes=1',
    '화면 표시 리비전, 루트 크기 또는 그리기 요소 수가 다릅니다.');
  return steps;
}

// iOS는 긴 기록을 `part=1/2 …`처럼 나눠 적는다.
function joinParts(lines) {
  if (lines.length === 1 && !lines[0].startsWith('part=')) return lines[0].trim();
  const parts = lines.map((line) => /^part=(\d+)\/(\d+) (.+)$/.exec(line));
  assert.ok(parts.length > 1 && parts.every(Boolean), '실행별 다중 숨김 레이아웃 기록이 하나여야 합니다.');
  assert.deepEqual(parts.map(([, index, count]) => [Number(index), Number(count)]),
    parts.map((_, index) => [index + 1, parts.length]), '나눠 적은 레이아웃 기록이 빠졌거나 순서가 다릅니다.');
  return parts.map(([, , , text]) => text).join('').trim();
}

// 묶음마다 Chrome에서 위에 보이는 순서를 읽었으므로 뒤집으면 그린 순서가 된다.
function overlapOrder({ nodes, hits }) {
  const ids = nodes.map(([id]) => id);
  return [0, 1, ...hits.flatMap((topToBottom) => topToBottom.toReversed().map((id) => ids.indexOf(id) + 2))];
}

function stageRects(nodes) {
  return [[0, 0, 320, 240], [10, 10, 235, 90], ...nodes.map(([, rect]) => rect)];
}

function verifySteps(log, runID, kind) {
  const root = kind === 'ROOT_STEP';
  const marker = 'SPINON_C124_' + kind + ' run_id=' + runID + ' ';
  const lines = log.split(/\r?\n/).filter((line) => line.includes(marker));
  assert.equal(lines.length, 3, '같은 실행에 표시 전환 기록이 세 개 있어야 합니다.');
  let previous = 0;
  let ids;
  return lines.map((line, step) => {
    const record = /^step=([012]) revision=([1-9]\d*) (.+)$/.exec(line.slice(line.indexOf(marker) + marker.length).trim());
    assert.ok(record, '표시 전환 단계와 문서 리비전 형식이 다릅니다.');
    assert.equal(Number(record[1]), step, '표시 전환 순서가 다릅니다.');
    const revision = Number(record[2]);
    assert.ok(Number.isSafeInteger(revision) && revision > previous, '문서 리비전이 증가하지 않았습니다.');
    previous = revision;
    const sizes = root ? 'layout_root=260x130 render_root=260x130 viewport=320x240 ' : '';
    assert.ok(record[3].startsWith(sizes), '배치와 장면에서 보고한 루트 크기가 다릅니다.');
    const expectedRects = root
      ? rootReference.phases[step].nodes.map(([, rect]) => rect)
      : stageRects(suppressedReference.phases[step].nodes);
    const order = root ? [[0, 1, 2, 3], [], [2]][step] : (step === 1 ? [0, 1, 5, 4] : [0, 1, 5]);
    const { frames, painted } = verifyFrameRecord(record[3].slice(sizes.length), expectedRects, order);
    const current = frames.map(({ node }) => node);
    ids ??= current;
    assert.deepEqual(current, ids, '표시 전환 중 노드가 교체됐습니다.');
    return { step, revision, frames, painted };
  });
}

function verifyFrameRecord(result, expectedRects, order) {
  const record = /^status=0 layout=ready frames=\[([^\]]+)\] paint=\[([^\]]*)\]$/.exec(result);
  assert.ok(record, '다중 숨김 레이아웃이나 페인트 순서가 누락되었습니다.');
  const frames = record[1].split(';').map((frame, index) => {
    const match = /^(\d+):node=(\d+),x=(\d+),y=(\d+),width=(\d+),height=(\d+)$/.exec(frame);
    assert.ok(match, '프레임 형식이 다릅니다.');
    assert.ok(match.slice(1).every((value) => String(Number(value)) === value),
      '양의 정수와 0을 십진수로 기록해야 합니다.');
    assert.equal(Number(match[1]), index);
    return { node: Number(match[2]), rect: match.slice(3).map(Number) };
  });
  // iOS는 초기 장면 교체 후 새 노드 번호를 사용한다.
  const ids = frames.map(({ node }) => node);
  assert.equal(new Set(ids).size, ids.length);
  assert.ok(ids.every((id) => Number.isSafeInteger(id) && id > 0));
  assert.deepEqual(frames.map(({ rect }) => rect), expectedRects);
  const painted = order.map((index, rank) => rank + ':' + ids[index]);
  assert.deepEqual(record[2] === '' ? [] : record[2].split(','), painted, '숨긴 요소 또는 잘못된 페인트 순서입니다.');
  return { frames, painted };
}
