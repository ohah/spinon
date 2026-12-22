import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import {
  closeSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  openSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

import {
  C124_IOS_PIXEL_CASES,
  compareC124IOSMetalPixelLogs,
  verifyC124MetalSequence,
} from './compare-c12-4-ios-metal-surface-pixels.mjs';
import { buildC124RuntimeMatrix } from './build-c12-4-runtime-matrix.mjs';
import {
  reference as extraReference, inheritedReference, suppressedReference, rootReference, semanticReference, flexOrderReference, flexLineReference, verifyDisplaySteps, verifyRootSteps,
  verifyMultipleHiddenInput, verifyMultipleHiddenLayout,
} from './compare-c12-4-multiple-hidden.mjs';

const repositoryRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const expectedDeviceUDID = 'ACA7BF91-E2D5-4CF7-909A-08D1AD95FF3D';
const bundleID = 'dev.spinon.bootstrap';
const appPath = resolve(repositoryRoot,
  'build/spinon/DerivedData/Build/Products/Debug-iphonesimulator/SpinonBootstrap.app');
const referencePath = resolve(repositoryRoot,
  'tests/fixtures/css/references/c12-4-stacking-context-v1.json');
const fixturePath = resolve(repositoryRoot, 'tests/fixtures/css/c12/runtime-stacking-context.js');
const batchID = `c124-ios-${new Date().toISOString().replaceAll(/[^0-9TZ]/g, '')}-${randomUUID().slice(0, 8)}`;
const evidenceDirectory = resolve(repositoryRoot,
  `spec/internal/evidence/c12-4-ios-metal-surface-pixels-${new Date().toISOString().slice(0, 10)}`,
  `run-${batchID}`);

function command(binary, args, { allowFailure = false, timeout = 120_000, env = process.env } = {}) {
  const result = spawnSync(binary, args, {
    cwd: repositoryRoot,
    encoding: 'utf8',
    env,
    timeout,
    maxBuffer: 32 * 1024 * 1024,
  });
  if (result.error || (!allowFailure && result.status !== 0)) {
    throw new Error(`${binary} ${args.join(' ')} 실패: ${result.error?.message ?? result.stderr ?? result.stdout}`);
  }
  return { status: result.status, stdout: result.stdout ?? '', stderr: result.stderr ?? '' };
}

function sha256(path) {
  return createHash('sha256').update(readFileSync(path)).digest('hex');
}

function delay(milliseconds) {
  return new Promise((resolveDelay) => setTimeout(resolveDelay, milliseconds));
}

function readText(path) {
  try {
    return readFileSync(path, 'utf8');
  } catch {
    return '';
  }
}

async function waitForRun(logPath, runID, timeoutMilliseconds = 60_000) {
  const deadline = Date.now() + timeoutMilliseconds;
  while (Date.now() < deadline) {
    const log = readText(logPath);
    const line = log.split(/\r?\n/).find((entry) =>
      entry.includes(`SPINON_C124_METAL_PIXEL status=`)
      && entry.split(/\s+/).includes(`run_id=${runID}`));
    if (line) return { line, log };
    await delay(200);
  }
  throw new Error(`${runID}: ${timeoutMilliseconds / 1000}초 안에 Metal 표본 결과를 받지 못했습니다.`);
}

function bootedSimulator() {
  const output = command('xcrun', ['simctl', 'list', 'devices', '--json']).stdout;
  const devices = JSON.parse(output).devices;
  const booted = Object.entries(devices).flatMap(([runtime, items]) =>
    items.filter(({ state }) => state === 'Booted').map((device) => ({ ...device, runtime })));
  assert.equal(booted.length, 1, 'Booted Simulator가 하나여야 합니다. 다른 시뮬레이터를 끄고 다시 실행하세요.');
  const simulator = booted[0];
  assert.equal(simulator.udid, expectedDeviceUDID, '고정 iPhone 17 Pro Simulator가 아닙니다.');
  assert.equal(simulator.name, 'iPhone 17 Pro', '대상 simulator 이름이 다릅니다.');
  assert.match(simulator.runtime, /iOS-26-2$/, '대상 iOS runtime이 26.2가 아닙니다.');
  return simulator;
}

async function main() {
  mkdirSync(evidenceDirectory, { recursive: true });
  const simulator = bootedSimulator();
  const xcode = command('xcodebuild', ['-version']).stdout.trim();
  const reference = JSON.parse(readFileSync(referencePath, 'utf8'));
  const referenceHash = sha256(referencePath);
  const fixtureHash = sha256(fixturePath);
  const matrix = await buildC124RuntimeMatrix();
  const extra = verifyMultipleHiddenInput(matrix);
  const [, inherited, suppressed, root, semantic, flexOrder, flexLine] = matrix.additionalSurfaceCases;
  assert.equal(matrix.summary.cases, 26);
  assert.equal(matrix.summary.nodes, 77);
  assert.equal(matrix.summary.expectedSupported, 22);
  assert.equal(matrix.summary.expectedRejected, 4);
  const matrixBytes = Buffer.from(`${JSON.stringify(matrix)}\n`);
  const matrixPath = resolve(evidenceDirectory, 'c12-4-runtime-matrix-input.json');
  writeFileSync(matrixPath, matrixBytes);
  const buildLogPath = resolve(evidenceDirectory, 'ios-simulator-build.log');
  const build = spawnSync('mise', [
    'exec', '--', 'env',
    'SPINON_ENABLE_C04_RUNTIME_GPU=1',
    'SPINON_ENABLE_C124_METAL_SURFACE_READBACK_FIXTURE_TEST=1',
    'bun', 'run', 'build:ios-sim',
  ], {
    cwd: repositoryRoot,
    encoding: 'utf8',
    timeout: 900_000,
    maxBuffer: 64 * 1024 * 1024,
  });
  writeFileSync(buildLogPath, `${build.stdout ?? ''}${build.stderr ?? ''}`);
  if (build.error || build.status !== 0) {
    throw new Error(`내부 readback fixture iOS Simulator build 실패. 로그: ${buildLogPath}`);
  }
  assert.ok(readText(buildLogPath).includes('** BUILD SUCCEEDED **'), 'xcodebuild 성공 marker가 없습니다.');
  assert.ok(existsSync(appPath), `앱 산출물이 없습니다: ${appPath}`);

  const appBinary = resolve(appPath, 'SpinonBootstrap');
  const install = command('xcrun', ['simctl', 'install', simulator.udid, appPath]);
  writeFileSync(resolve(evidenceDirectory, 'install.log'), `${install.stdout}${install.stderr}`);
  const dataContainer = command('xcrun', [
    'simctl', 'get_app_container', simulator.udid, bundleID, 'data',
  ]).stdout.trim();
  const matrixInContainer = resolve(dataContainer, 'Documents', 'c12-4-runtime-matrix-input.json');
  copyFileSync(matrixPath, matrixInContainer);
  assert.equal(sha256(matrixInContainer), sha256(matrixPath),
    'Simulator Documents matrix 입력 hash가 다릅니다.');

  const unifiedLogPath = resolve(evidenceDirectory, 'unified.log');
  const logFile = openSync(unifiedLogPath, 'a');
  const logPredicate = [
    'process == "SpinonBootstrap"',
    'AND (eventMessage CONTAINS[c] "SPINON_C124_METAL_"',
    'OR eventMessage CONTAINS[c] "SPINON_C124_MULTIPLE_HIDDEN"',
    'OR eventMessage CONTAINS[c] "SPINON_C124_DISPLAY_STEP"',
    'OR eventMessage CONTAINS[c] "SPINON_C124_ROOT_"',
    'OR eventMessage CONTAINS[c] "SPINON_C124_VISIBILITY_RECOVERY")',
  ].join(' ');
  const logStream = spawn('xcrun', [
    'simctl', 'spawn', simulator.udid, 'log', 'stream', '--style', 'compact',
    '--predicate', logPredicate,
  ], { cwd: repositoryRoot, stdio: ['ignore', logFile, logFile] });
  closeSync(logFile);
  await delay(800);

  const perCaseRunIDs = {};
  const capturedLines = [];
  const visibilityRecovery = [];
  try {
    for (const fixtureCase of C124_IOS_PIXEL_CASES) {
      const caseRunID = `${batchID}-${fixtureCase.caseID}-${randomUUID().slice(0, 6)}`;
      perCaseRunIDs[fixtureCase.caseID] = caseRunID;
      const launchPath = resolve(evidenceDirectory, `${fixtureCase.caseID}.launch.txt`);
      const screenshotPath = resolve(evidenceDirectory, `${fixtureCase.caseID}.png`);
      command('xcrun', ['simctl', 'terminate', simulator.udid, bundleID], { allowFailure: true });
      const pixelCaseArgument = fixtureCase.direction === 'matrix'
        ? ['matrix', fixtureCase.matrixID ?? fixtureCase.caseID, fixtureCase.sampleIndex]
          .filter((field) => field !== undefined).join(',')
        : `${fixtureCase.direction},${fixtureCase.blueOrder},${fixtureCase.redOrder}`;
      const launch = command('xcrun', [
        'simctl', 'launch', '--terminate-running-process', simulator.udid, bundleID,
        `--spinon-c124-metal-surface-readback=${pixelCaseArgument}`,
        `--spinon-c124-metal-surface-run=${caseRunID}`,
      ]);
      writeFileSync(launchPath, `${launch.stdout}${launch.stderr}`);
      const { line, log } = await waitForRun(unifiedLogPath, caseRunID);
      if (fixtureCase.caseID === 'display-none-visibility-hidden') {
        assert.ok(log.includes(
          `SPINON_C124_VISIBILITY_RECOVERY status=passed run_id=${caseRunID}`,
        ), 'visibility:collapse 거부 뒤 같은 iOS host 복구 marker가 없습니다.');
        visibilityRecovery.push({
          caseID: fixtureCase.caseID,
          runID: caseRunID,
          status: 'passed',
        });
      }
      capturedLines.push(line);
      const screenshot = command('xcrun', [
        'simctl', 'io', simulator.udid, 'screenshot', screenshotPath,
      ], { timeout: 30_000 });
      assert.equal(screenshot.status, 0);
      const parsed = compareC124IOSMetalPixelLogs(line, {
        runID: caseRunID,
        expectedCases: [fixtureCase],
      });
      assert.equal(parsed.comparisonCount, 1);
      verifyC124MetalSequence(log, caseRunID, fixtureCase.caseID);
      command('xcrun', ['simctl', 'terminate', simulator.udid, bundleID], { allowFailure: true });
    }
  } finally {
    logStream.kill('SIGTERM');
    await Promise.race([
      new Promise((resolveClose) => logStream.once('close', resolveClose)),
      delay(2_000),
    ]);
    command('xcrun', ['simctl', 'terminate', simulator.udid, bundleID], { allowFailure: true });
  }

  const fullLog = readText(unifiedLogPath);
  for (const [caseID, runID] of Object.entries(perCaseRunIDs)) {
    verifyC124MetalSequence(fullLog, runID, caseID);
  }
  const completeLog = capturedLines.join('\n');
  const comparison = compareC124IOSMetalPixelLogs(completeLog, {
    runID: batchID,
    runIDs: perCaseRunIDs,
  });
  const result = {
    ...comparison,
    ...Object.fromEntries([
      ['flexOrder', flexOrder, flexOrderReference],
      ['flexLine', flexLine, flexLineReference],
    ].map(([name, fixture, reference]) => [name, {
      fixtureSha256: fixture.sha256,
      chromium: reference.chromium,
      layouts: C124_IOS_PIXEL_CASES.filter(({ matrixID }) => matrixID === fixture.id)
        .map(({ caseID }) => verifyMultipleHiddenLayout(fullLog, perCaseRunIDs[caseID], reference)),
    }])),
    semantic: {
      fixtureSha256: semantic.sha256,
      chromium: semanticReference.chromium,
      ...verifyMultipleHiddenLayout(fullLog, perCaseRunIDs[semantic.id], semanticReference),
    },
    root: {
      fixtureSha256: root.sha256,
      chromium: rootReference.chromium,
      steps: verifyRootSteps(fullLog, perCaseRunIDs[root.id]),
    },
    suppressed: {
      fixtureSha256: suppressed.sha256,
      chromium: suppressedReference.chromium,
      steps: verifyDisplaySteps(fullLog, perCaseRunIDs[suppressed.id]),
    },
    inherited: {
      fixtureSha256: inherited.sha256,
      chromium: inheritedReference.chromium,
      ...verifyMultipleHiddenLayout(fullLog, perCaseRunIDs[inherited.id], inheritedReference),
    },
    multipleHidden: {
      fixtureSha256: extra.sha256,
      chromium: extraReference.chromium,
      ...verifyMultipleHiddenLayout(fullLog, perCaseRunIDs[extra.id]),
    },
    batchID,
    simulator: {
      name: simulator.name,
      udid: simulator.udid,
      runtime: simulator.runtime,
      deviceTypeIdentifier: simulator.deviceTypeIdentifier,
    },
    xcode,
    renderer: 'wgpu Metal CAMetalLayer surface texture COPY_SRC readback',
    sameHostVisibilityRecovery: visibilityRecovery,
    fixtures: {
      referenceSha256: referenceHash,
      fixtureSha256: fixtureHash,
      matrixInputSha256: sha256(matrixPath),
      inventorySha256: matrix.inventory.sha256,
      chromeReferenceBrowserVersion: reference.chromium.version,
    },
    perCaseRunIDs,
    limitations: [
      'iOS Simulator 결과이며 실제 iPhone GPU 결과가 아니다.',
      'Flex 8개와 단일 숨김·다중 숨김·가시성 상속·배치 억제·루트·구조 요소 각 한 표본, 겹친 Flex 장면의 다섯 표본을 비교했다.',
      'WPT 적합성 판정, 전체 C12.4 scene, 전체 CSS 지원을 의미하지 않는다.',
    ],
  };
  writeFileSync(resolve(evidenceDirectory, 'surface-pixel-records.log'), `${completeLog}\n`);
  writeFileSync(resolve(evidenceDirectory, 'comparison.json'), `${JSON.stringify(result, null, 2)}\n`);
  writeFileSync(resolve(evidenceDirectory, 'metadata.json'), `${JSON.stringify({
    batchID,
    simulator: result.simulator,
    xcode,
    appBundleID: bundleID,
    appBinarySha256: sha256(appBinary),
    referenceSha256: referenceHash,
    fixtureSha256: fixtureHash,
    matrixInputSha256: sha256(matrixPath),
    inventorySha256: matrix.inventory.sha256,
    startedAt: batchID,
  }, null, 2)}\n`);
  writeFileSync(resolve(evidenceDirectory, 'README.md'), [
    '# C12.4 iOS Metal surface 표면 표본',
    '',
    `- 결과: ${result.comparisonCount}/${C124_IOS_PIXEL_CASES.length} 통과, 채널별 허용 오차 0`,
    `- 장치: ${simulator.name} · ${simulator.runtime} · ${simulator.udid}`,
    `- 빌드: ${xcode.replaceAll('\n', ' / ')}`,
    '- 각 조합은 새 앱 프로세스에서 V8 fixture를 변경하고 실제 `CAMetalLayer` WGPU surface texture를 복사해 읽었다.',
    '- 단일 숨김 장면에서 잘못된 변경을 거부한 뒤 같은 호스트의 복구를 확인했다. 별도 장면은 숨긴 요소 세 개의 프레임과 페인트 순서를 검사했다.',
    '- 화면 이미지는 case별 `.png`, 원본 통합 로그는 `unified.log`, 비교 결과는 `comparison.json`에 있다.',
    '- 이 결과는 Simulator 표본으로 한정하며 WPT 적합성이나 전체 CSS 지원을 판정하지 않는다.',
    '',
  ].join('\n'));
  process.stdout.write(`iOS Metal surface 표본 ${result.comparisonCount}/${C124_IOS_PIXEL_CASES.length} 통과 · ${evidenceDirectory}\n`);
}

main().catch((error) => {
  try {
    mkdirSync(evidenceDirectory, { recursive: true });
    writeFileSync(resolve(evidenceDirectory, 'failure.txt'), `${error.stack ?? error}\n`);
    const simulator = bootedSimulator();
    const logs = command('xcrun', [
      'simctl', 'spawn', simulator.udid, 'log', 'show', '--last', '10m', '--style', 'compact',
      '--predicate', 'process == "SpinonBootstrap" AND eventMessage CONTAINS[c] "SPINON_C124_METAL_"',
    ], { allowFailure: true, timeout: 30_000 });
    writeFileSync(resolve(evidenceDirectory, 'failure-unified.log'), `${logs.stdout}${logs.stderr}`);
  } catch {
    // Failure evidence is best-effort; preserve the primary failure below.
  }
  process.stderr.write(`${error.stack ?? error}\n증거 경로: ${evidenceDirectory}\n`);
  process.exitCode = 1;
});
