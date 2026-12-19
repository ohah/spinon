import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

export const reference = JSON.parse(readFileSync(
  new URL('../../tests/fixtures/css/references/c12-4-multiple-hidden-leaves.json', import.meta.url), 'utf8',
));

export const inheritedReference = JSON.parse(readFileSync(
  new URL('../../tests/fixtures/css/references/c12-4-inherited-visibility.json', import.meta.url), 'utf8',
));

export function verifyMultipleHiddenInput(matrix) {
  const [extra, inherited] = matrix.additionalSurfaceCases;
  assert.equal(matrix.additionalSurfaceCases.length, 2);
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
  assert.ok(expected === reference || expected === inheritedReference);
  const marker = 'SPINON_C124_MULTIPLE_HIDDEN run_id=' + runID + ' ';
  const lines = log.split(/\r?\n/).filter((line) => line.includes(marker));
  assert.equal(lines.length, 1, '실행별 다중 숨김 레이아웃 기록이 하나여야 합니다.');
  const result = lines[0].split(marker)[1].trim();
  const record = /^status=0 layout=ready frames=\[([^\]]+)\] paint=\[([^\]]+)\]$/.exec(result);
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
  assert.equal(new Set(ids).size, 7);
  assert.ok(ids.every((id) => Number.isSafeInteger(id) && id > 0));
  assert.deepEqual(frames.map(({ rect }) => rect), [
    [0, 0, 320, 240], [10, 10, 235, 90], ...expected.nodes.map(([, rect]) => rect),
  ]);
  const order = expected === inheritedReference ? [0, 1, 2, 5, 6] : [0, 1, 2, 5];
  const painted = order.map((index, rank) => rank + ':' + ids[index]);
  assert.deepEqual(record[2].split(','), painted, '숨긴 요소 또는 잘못된 페인트 순서입니다.');
  return { frames, painted };
}
