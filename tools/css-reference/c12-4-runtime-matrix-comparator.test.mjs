import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import { buildC124RuntimeMatrix } from './build-c12-4-runtime-matrix.mjs';

const repositoryRoot = resolve(fileURLToPath(new URL('../..', import.meta.url)));
const comparatorPath = join(repositoryRoot, 'tools/css-reference/compare-c12-4-runtime-matrix.mjs');

async function passingCapture() {
  const [matrix, inventory, reference] = await Promise.all([
    buildC124RuntimeMatrix(),
    import('../../tests/fixtures/css/c12/stacking-context-inventory.json', { with: { type: 'json' } })
      .then(({ default: value }) => value),
    import('../../tests/fixtures/css/references/c12-4-stacking-context-v1.json', { with: { type: 'json' } })
      .then(({ default: value }) => value),
  ]);
  const results = matrix.cases.map((fixtureCase, index) => {
    const expected = fixtureCase.expected.kind === 'supported' ? 'ready' : 'reject';
    let report;
    if (expected === 'reject') {
      const diagnostic = fixtureCase.expected.property === 'pseudo-element'
        ? 'cascade_error=지원하지 않는 CSS 선언 content'
        : fixtureCase.expected.property
          ? `node=Some(3) property=Some("${fixtureCase.expected.property}")`
          : 'TypeError: showModal is not a function';
      report = `status=-1 op=eval ${diagnostic}`;
    } else {
      const referenceCase = reference.observations[0].cases[index];
      const nodeFrames = referenceCase.nodes.map((node, nodeIndex) => {
          const expectedNode = fixtureCase.nodeIds[nodeIndex];
          assert.equal(node.id, expectedNode);
          if (!node.hasLayoutBox) {
            return `${nodeIndex + 2}:node=${nodeIndex + 3},x=0,y=0,width=0,height=0`;
          }
          const x = node.frameRelativeToStage.x + inventory.layout.originCssPx.x;
          const y = node.frameRelativeToStage.y + inventory.layout.originCssPx.y;
          return `${nodeIndex + 2}:node=${nodeIndex + 3},x=${x},y=${y},width=${node.frameRelativeToStage.width},height=${node.frameRelativeToStage.height}`;
      });
      const frames = [
        '0:node=1,x=0,y=0,width=320,height=240',
        '1:node=2,x=0,y=0,width=280,height=200',
        ...nodeFrames,
      ];
      if (fixtureCase.stylesheetRules.length > 0) {
        frames.push(`${frames.length}:node=${fixtureCase.nodeIds.length + 3},x=0,y=0,width=0,height=0`);
      }
      const noPaintNodeIds = new Set(referenceCase.nodes.flatMap((node, nodeIndex) => {
        const hasPaintBox = node.hasLayoutBox
          && node.properties.display !== 'none'
          && node.properties.visibility !== 'hidden'
          && node.frameRelativeToStage.width > 0
          && node.frameRelativeToStage.height > 0;
        return hasPaintBox ? [] : [String(nodeIndex + 3)];
      }));
      const paintNodeIds = frames.flatMap((frame) => {
        const fields = frame.match(/node=(\d+),x=([^,]+),y=([^,]+),width=([^,]+),height=([^,]+)/);
        if (!fields || Number(fields[4]) <= 0 || Number(fields[5]) <= 0) return [];
        const nodeId = fields[1];
        return noPaintNodeIds.has(nodeId) ? [] : [nodeId];
      });
      const sourceOrder = new Map(paintNodeIds.map((nodeId, nodeIndex) => [nodeId, nodeIndex]));
      const nodesAbove = new Map(paintNodeIds.map((nodeId) => [nodeId, new Set()]));
      const incomingCounts = new Map(paintNodeIds.map((nodeId) => [nodeId, 0]));
      for (const sample of referenceCase.samples) {
        const topToBottom = sample.hitTestTopToBottom.map((id) => {
          const nodeIndex = fixtureCase.nodeIds.indexOf(id);
          assert.notEqual(nodeIndex, -1, `${fixtureCase.id}/${sample.id}: hit-test node가 fixture에 없습니다.`);
          return String(nodeIndex + 3);
        });
        for (let sampleIndex = 0; sampleIndex + 1 < topToBottom.length; sampleIndex += 1) {
          const top = topToBottom[sampleIndex];
          const below = topToBottom[sampleIndex + 1];
          assert.ok(nodesAbove.has(top) && nodesAbove.has(below),
            `${fixtureCase.id}/${sample.id}: hit-test sample에 paint되지 않는 node가 있습니다.`);
          if (nodesAbove.get(below).has(top)) continue;
          nodesAbove.get(below).add(top);
          incomingCounts.set(top, incomingCounts.get(top) + 1);
        }
      }
      const ready = paintNodeIds.filter((nodeId) => incomingCounts.get(nodeId) === 0);
      const orderedPaintNodeIds = [];
      while (ready.length > 0) {
        ready.sort((left, right) => sourceOrder.get(left) - sourceOrder.get(right));
        const nodeId = ready.shift();
        orderedPaintNodeIds.push(nodeId);
        for (const nodeAbove of nodesAbove.get(nodeId)) {
          const incomingCount = incomingCounts.get(nodeAbove) - 1;
          incomingCounts.set(nodeAbove, incomingCount);
          if (incomingCount === 0) ready.push(nodeAbove);
        }
      }
      assert.equal(orderedPaintNodeIds.length, paintNodeIds.length,
        `${fixtureCase.id}: Chromium hit-test 표본 순서가 서로 모순됩니다.`);
      const paintOrder = orderedPaintNodeIds.map((nodeId, paintIndex) => `${paintIndex}:${nodeId}`).join(',');
      report = `status=0 layout=ready node_frames_css_px=[${frames.join(';')}] paint_node_order=[${paintOrder}]`;
    }
    return {
      index,
      id: fixtureCase.id,
      expected,
      actual: expected,
      reasonMatched: true,
      matched: true,
      report,
    };
  });
  return {
    schema: 'spinon-c124-ios-runtime-matrix/v1',
    runID: 'c124-ios-matrix-test-run',
    platform: 'iOS Simulator',
    device: 'iPhone',
    osVersion: '26.2',
    inventorySHA256: matrix.inventory.sha256,
    status: 'matched',
    cases: 26,
    nodes: 77,
    expectedReady: 22,
    expectedRejected: 4,
    matched: 26,
    results,
    error: null,
  };
}

function compare(capture) {
  const directory = mkdtempSync(join(tmpdir(), 'spinon-c124-matrix-'));
  try {
    const evidencePath = join(directory, 'capture.json');
    writeFileSync(evidencePath, JSON.stringify(capture));
    return spawnSync(process.execPath, [comparatorPath, evidencePath], {
      cwd: repositoryRoot,
      encoding: 'utf8',
      timeout: 30_000,
    });
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

test('공통 비교기는 정상 iOS matrix에서 모든 Chromium frame을 확인한다', async () => {
  const result = compare(await passingCapture());
  assert.equal(result.status, 0, result.stderr);
  const comparison = JSON.parse(result.stdout);
  assert.equal(comparison.status, 'matched');
  assert.equal(comparison.platform, 'iPhone · iOS 26.2 Simulator');
  assert.equal(comparison.cases, 26);
  assert.equal(comparison.supportedCases, 22);
  assert.equal(comparison.rejectedCases, 4);
  assert.equal(comparison.comparedNodes, 66);
  assert.equal(comparison.maximumAbsoluteErrorCssPx, 0);
});

test('공통 비교기는 잘못된 inventory hash를 거부한다', async () => {
  const capture = await passingCapture();
  capture.inventorySHA256 = '0'.repeat(64);
  const result = compare(capture);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /inventory hash가 다릅니다/);
});

test('공통 비교기는 중복 case와 허용치를 넘는 개별 frame 오차를 거부한다', async () => {
  const duplicateCase = await passingCapture();
  duplicateCase.results[1].id = duplicateCase.results[0].id;
  const duplicateResult = compare(duplicateCase);
  assert.notEqual(duplicateResult.status, 0);
  assert.match(duplicateResult.stderr, /중복되었습니다/);

  const geometryMismatch = await passingCapture();
  geometryMismatch.results[0].report = geometryMismatch.results[0].report.replace(
    'x=30,y=30,width=110,height=60', 'x=31,y=30,width=110,height=60',
  );
  const geometryResult = compare(geometryMismatch);
  assert.notEqual(geometryResult.status, 0);
  assert.match(geometryResult.stderr, /frame differs|geometry\/paint order/);
});

test('공통 비교기는 기대 속성과 다른 거부 진단을 통과시키지 않는다', async () => {
  const capture = await passingCapture();
  const rejected = capture.results.find(({ expected }) => expected === 'reject');
  rejected.report = 'status=-1 op=eval node=Some(3) property=Some("z-index")';
  const result = compare(capture);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /진단이 없습니다/);
});

test('공통 비교기는 layout box가 없는 display:none node의 zero-frame sentinel을 검증한다', async () => {
  const missingSentinel = await passingCapture();
  const mixedCase = missingSentinel.results.find(({ id }) => id === 'display-none-visibility-hidden');
  mixedCase.report = mixedCase.report.replace(/;\d+:node=5,x=0,y=0,width=0,height=0/, '');
  const missingResult = compare(missingSentinel);
  assert.notEqual(missingResult.status, 0);
  assert.match(missingResult.stderr, /frame 개수가 다릅니다/);

  const nonzeroSentinel = await passingCapture();
  const nonzeroCase = nonzeroSentinel.results.find(({ id }) => id === 'display-none-visibility-hidden');
  nonzeroCase.report = nonzeroCase.report.replace(
    'node=5,x=0,y=0,width=0,height=0', 'node=5,x=1,y=0,width=0,height=0',
  );
  const nonzeroResult = compare(nonzeroSentinel);
  assert.notEqual(nonzeroResult.status, 0);
  assert.match(nonzeroResult.stderr, /sentinel이 0이 아닙니다/);
});

test('공통 비교기는 hidden leaf의 layout frame 누락과 paint 포함을 거부한다', async () => {
  const missingFrame = await passingCapture();
  const missingFrameCase = missingFrame.results.find(({ id }) => id === 'display-none-visibility-hidden');
  missingFrameCase.report = missingFrameCase.report.replace(/;\d+:node=4,x=[^;\]]+/, '');
  const missingFrameResult = compare(missingFrame);
  assert.notEqual(missingFrameResult.status, 0);
  assert.match(missingFrameResult.stderr, /frame 개수가 다릅니다/);

  const paintedHidden = await passingCapture();
  const paintedHiddenCase = paintedHidden.results.find(({ id }) => id === 'display-none-visibility-hidden');
  paintedHiddenCase.report = paintedHiddenCase.report.replace('paint_node_order=[', 'paint_node_order=[99:4,');
  const paintedHiddenResult = compare(paintedHidden);
  assert.notEqual(paintedHiddenResult.status, 0);
  assert.match(paintedHiddenResult.stderr, /hidden leaf가 paint order에 있습니다/);
});

test('공통 비교기는 expected와 모순되는 실제 runtime 결과를 거부한다', async () => {
  for (const [expected, actual] of [['ready', 'reject'], ['reject', 'ready']]) {
    const capture = await passingCapture();
    const targetCase = capture.results.find((item) => item.expected === expected);
    targetCase.actual = actual;
    targetCase.matched = true;
    const result = compare(capture);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /실제 결과가 고정 inventory 기대값과 다릅니다/);
  }
});

test('공통 비교기는 중복 paint node ID와 rank를 거부한다', async () => {
  const duplicateNodeCapture = await passingCapture();
  const duplicateNodeCase = duplicateNodeCapture.results.find(({ id }) => id === 'root-negative-flow');
  const duplicateNodeMatch = duplicateNodeCase.report.match(/paint_node_order=\[([^\]]*)\]/);
  assert.ok(duplicateNodeMatch, 'paint order report가 없습니다.');
  const duplicateNodeEntries = duplicateNodeMatch[1].split(',');
  const firstNodeId = duplicateNodeEntries[0].split(':')[1];
  const secondRank = duplicateNodeEntries[1].split(':')[0];
  duplicateNodeEntries[1] = `${secondRank}:${firstNodeId}`;
  duplicateNodeCase.report = duplicateNodeCase.report.replace(
    duplicateNodeMatch[0], `paint_node_order=[${duplicateNodeEntries.join(',')}]`,
  );
  const duplicateNodeResult = compare(duplicateNodeCapture);
  assert.notEqual(duplicateNodeResult.status, 0);
  assert.match(duplicateNodeResult.stderr, /paint node ID가 중복되었습니다/);

  const capture = await passingCapture();
  const paintCase = capture.results.find(({ id }) => id === 'root-negative-flow');
  const paintOrderMatch = paintCase.report.match(/paint_node_order=\[([^\]]*)\]/);
  assert.ok(paintOrderMatch, 'paint order report가 없습니다.');
  const entries = paintOrderMatch[1].split(',');
  assert.ok(entries.length > 1, 'paint order fixture에 node가 두 개 이상 있어야 합니다.');
  const firstRank = entries[0].split(':')[0];
  const secondNodeId = entries[1].split(':')[1];
  entries[1] = `${firstRank}:${secondNodeId}`;
  paintCase.report = paintCase.report.replace(
    paintOrderMatch[0], `paint_node_order=[${entries.join(',')}]`,
  );
  const result = compare(capture);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /paint rank가 중복되었습니다/);
});

test('공통 비교기는 Chromium hit-test 표본과 역전된 paint 순서를 거부한다', async () => {
  const capture = await passingCapture();
  const paintCase = capture.results.find(({ id }) => id === 'root-negative-flow');
  const paintOrderMatch = paintCase.report.match(/paint_node_order=\[([^\]]*)\]/);
  assert.ok(paintOrderMatch, 'paint order report가 없습니다.');
  const entries = paintOrderMatch[1].split(',');
  const negativeIndex = entries.findIndex((entry) => entry.split(':')[1] === '3');
  const flowIndex = entries.findIndex((entry) => entry.split(':')[1] === '4');
  assert.notEqual(negativeIndex, -1, 'negative stacking node rank가 없습니다.');
  assert.notEqual(flowIndex, -1, 'in-flow node rank가 없습니다.');
  const negativeRank = entries[negativeIndex].split(':')[0];
  const flowRank = entries[flowIndex].split(':')[0];
  entries[negativeIndex] = `${flowRank}:3`;
  entries[flowIndex] = `${negativeRank}:4`;
  paintCase.report = paintCase.report.replace(
    paintOrderMatch[0], `paint_node_order=[${entries.join(',')}]`,
  );
  const result = compare(capture);
  assert.notEqual(result.status, 0);
  assert.match(result.stdout, /"status": "mismatch"/);
  assert.match(result.stderr, /paint rank가 고정 Chromium hit-test 표본 순서와 다릅니다/);
});
