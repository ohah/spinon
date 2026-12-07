import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { execFileSync, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const evidence = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(evidence, '../../../../../');
const site = path.join(repo, 'build/spinon/tailnet-curated-site-pass26-2026-12-08');
const preview = '/Users/yoonhb/Library/Application Support/SpinonPreview';
const backup = '/Users/yoonhb/Library/Application Support/SpinonPreview/backup/c11-4-fit-content-calc-pass26-pass09-2026-12-08';
const remoteBase = 'https://macstudio.tailed42f2.ts.net/spinon/';
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const mode = process.argv[2];
const reportPaths = {
  preflight: path.join(evidence, 'tailnet-preflight-pass26-pass09.json'),
  copy: path.join(evidence, 'tailnet-copy-pass26-pass09.json'),
  verify: path.join(evidence, 'tailnet-served-verification-pass26-pass09.json'),
};

function assertRealDirectory(dir) {
  const stat = fs.lstatSync(dir);
  assert.ok(stat.isDirectory() && !stat.isSymbolicLink(), `일반 디렉터리가 아님: ${dir}`);
}

function walk(dir, prefix = '') {
  const result = [];
  for (const entry of fs.readdirSync(path.join(dir, prefix), { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
    const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
    assert.ok(!entry.isSymbolicLink(), `심볼릭 링크를 거부함: ${rel}`);
    if (entry.isDirectory()) result.push(...walk(dir, rel));
    else if (entry.isFile()) result.push(rel.split(path.sep).join('/'));
    else throw new Error(`지원하지 않는 파일: ${rel}`);
  }
  return result;
}

function sourceRoutes() {
  assertRealDirectory(site);
  const routes = new Map();
  const add = (source, route) => {
    assert.ok(!route.startsWith('/') && route.split('/').every((part) => part && part !== '.' && part !== '..') && !route.includes('\\'), `잘못된 route: ${route}`);
    const absolute = path.resolve(repo, source);
    assert.ok(absolute.startsWith(`${repo}${path.sep}`), `저장소 바깥 source: ${source}`);
    assert.ok(!routes.has(route), `중복 route: ${route}`);
    const stat = fs.lstatSync(absolute);
    assert.ok(stat.isFile() && !stat.isSymbolicLink(), `일반 파일이 아님: ${source}`);
    routes.set(route, { source: absolute, sourcePath: source, route });
  };
  for (const route of walk(site)) add(path.relative(repo, path.join(site, route)), route);
  const raw = [
    ['spec/STATUS.md', 'STATUS.md'],
    ['spec/0008-css-compatibility.md', '0008-css-compatibility.md'],
    ['spec/internal/0059-c11-grid-layout.md', 'internal/0059-c11-grid-layout.md'],
    ['plan/c11-4-cyclic-fit-content-calc-root-html-runtime.md', 'plan/c11-4-cyclic-fit-content-calc-root-html-runtime.md'],
    ['plan/c11-4-cyclic-fit-content-calc-root-html-runtime-plan-review-20-pass08.md', 'plan/c11-4-cyclic-fit-content-calc-root-html-runtime-plan-review-20-pass08.md'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/chrome-reference.md', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/chrome-reference.md'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/chrome-capture.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/chrome-capture.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass03.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass03.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass03.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass03.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass03.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass03.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass02.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass02.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass02.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass02.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass02.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass02.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass04.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass04.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass04.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass04.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass04.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass04.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass05.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass05.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass05.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass05.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass05.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass05.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass06.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass06.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass06.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass06.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass06.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass06.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass07.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass07.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass07.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass07.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass07.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass07.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass25-pass05.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass25-pass05.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass25-pass06.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass25-pass06.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass25-pass06.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass25-pass06.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass25-pass06.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass25-pass06.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-live-check-mobile-pass26.png', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-live-check-mobile-pass26.png'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-live-check-desktop-pass26.png', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-live-check-desktop-pass26.png'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass08.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-preflight-pass26-pass08.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass08.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-copy-pass26-pass08.json'],
    ['spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass08.json', 'internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/tailnet-served-verification-pass26-pass08.json'],
  ];
  for (const [source, route] of raw) add(source, route);
  const evidencePrefix = 'spec/internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25';
  for (const route of walk(path.join(repo, evidencePrefix))) {
    if (route.startsWith('sync-tailnet-') || route.startsWith('tailnet-')) continue;
    add(`${evidencePrefix}/${route}`, `internal/evidence/c11-4-root-html-fit-content-calc-runtime-2026-11-30/current-source-pass25/${route}`);
  }
  return [...routes.values()].sort((a, b) => a.route.localeCompare(b.route));
}

function inspectTarget(route) {
  let current = preview;
  for (const part of route.split('/')) {
    current = path.join(current, part);
    try {
      const stat = fs.lstatSync(current);
      assert.ok(!stat.isSymbolicLink(), `target 심볼릭 링크를 거부함: ${route}`);
      if (current !== path.join(preview, route)) assert.ok(stat.isDirectory(), `target 부모가 디렉터리가 아님: ${route}`);
      else assert.ok(stat.isFile(), `target이 일반 파일이 아님: ${route}`);
    } catch (error) {
      if (error.code === 'ENOENT') return { exists: false };
      throw error;
    }
  }
  const bytes = fs.readFileSync(current);
  return { exists: true, bytes: bytes.length, sha256: sha256(bytes) };
}

function inspectServer() {
  const status = JSON.parse(execFileSync('tailscale', ['status', '--json'], { encoding: 'utf8' }));
  assert.equal(status.BackendState, 'Running', 'Tailscale backend가 Running이어야 함');
  assertRealDirectory(preview);
  const pids = [...new Set(execFileSync('lsof', ['-nP', '-t', '-iTCP:8768', '-sTCP:LISTEN'], { encoding: 'utf8' }).trim().split(/\s+/).filter(Boolean))];
  assert.equal(pids.length, 1, `8768 listener가 하나여야 함: ${pids.join(',')}`);
  const pid = pids[0];
  const command = execFileSync('ps', ['-p', pid, '-o', 'args='], { encoding: 'utf8' }).trim();
  assert.ok(command.includes('tailnet-preview-server.mjs'), `예상하지 못한 preview server: ${command}`);
  return { backendState: status.BackendState, pid: Number(pid), command };
}

function changedTargetHandles(items) {
  const open = [];
  for (const item of items.filter((candidate) => candidate.target.exists && candidate.sourceSha256 !== candidate.target.sha256)) {
    const target = path.join(preview, item.route);
    const result = spawnSync('lsof', ['-nP', '--', target], { encoding: 'utf8', maxBuffer: 1024 * 1024 });
    assert.ok(result.status === 0 || result.status === 1, `lsof 실패: ${result.stderr}`);
    for (const row of result.stdout.trim().split('\n').slice(1).filter(Boolean)) open.push({ route: item.route, row });
  }
  return open;
}

assert.ok(['preflight', 'copy', 'verify'].includes(mode), '사용법: node sync-tailnet-pass26-pass09.mjs preflight|copy|verify');
assertRealDirectory(preview);
const server = inspectServer();
const sources = sourceRoutes();

if (mode === 'preflight') {
  assert.ok(!fs.existsSync(reportPaths.preflight), '기존 preflight 보고서를 덮어쓰지 않음');
  assert.ok(!fs.existsSync(backup), `기존 backup 보존: ${backup}`);
  const items = sources.map((entry) => {
    const bytes = fs.readFileSync(entry.source);
    const target = inspectTarget(entry.route);
    return { ...entry, sourceBytes: bytes.length, sourceSha256: sha256(bytes), target };
  });
  const openHandles = changedTargetHandles(items);
  assert.equal(openHandles.length, 0, `교체할 route가 사용 중임: ${JSON.stringify(openHandles)}`);
  const report = {
    server,
    preview,
    backup,
    routeCount: items.length,
    changedRouteCount: items.filter((item) => !item.target.exists || item.target.sha256 !== item.sourceSha256).length,
    changedBytes: items.filter((item) => !item.target.exists || item.target.sha256 !== item.sourceSha256).reduce((sum, item) => sum + item.sourceBytes, 0),
    noDeletes: true,
    openHandles,
    routes: items.map(({ source, ...item }) => item),
  };
  fs.writeFileSync(reportPaths.preflight, `${JSON.stringify(report, null, 2)}\n`, { flag: 'wx' });
  process.stdout.write(`${JSON.stringify({ ...report, routes: undefined }, null, 2)}\n`);
} else if (mode === 'copy') {
  assert.ok(fs.existsSync(reportPaths.preflight), 'copy 전에 preflight를 실행해야 함');
  assert.ok(!fs.existsSync(reportPaths.copy), '기존 copy 보고서를 덮어쓰지 않음');
  assert.ok(!fs.existsSync(backup), `기존 backup 보존: ${backup}`);
  const preflight = JSON.parse(fs.readFileSync(reportPaths.preflight, 'utf8'));
  assert.equal(preflight.routeCount, sources.length);
  assert.equal(preflight.server.pid, server.pid, 'server PID가 preflight와 다름');
  const current = sources.map((entry) => {
    const prior = preflight.routes.find((candidate) => candidate.route === entry.route);
    assert.ok(prior, `preflight route 누락: ${entry.route}`);
    const bytes = fs.readFileSync(entry.source);
    assert.equal(sha256(bytes), prior.sourceSha256, `preflight 이후 source 변경: ${entry.route}`);
    const target = inspectTarget(entry.route);
    assert.equal(target.exists, prior.target.exists, `preflight 이후 target 상태 변경: ${entry.route}`);
    if (target.exists) assert.equal(target.sha256, prior.target.sha256, `preflight 이후 target 변경: ${entry.route}`);
    return { entry, prior, bytes, target };
  });
  const openHandles = changedTargetHandles(current.map(({ entry, prior }) => ({ route: entry.route, sourceSha256: prior.sourceSha256, target: prior.target })));
  assert.equal(openHandles.length, 0, `교체할 route가 사용 중임: ${JSON.stringify(openHandles)}`);
  fs.mkdirSync(backup, { recursive: true });
  const copied = [];
  for (const { entry, prior, bytes, target } of current) {
    const destination = path.join(preview, entry.route);
    fs.mkdirSync(path.dirname(destination), { recursive: true });
    if (target.exists && target.sha256 !== prior.sourceSha256) {
      const backupPath = path.join(backup, entry.route);
      fs.mkdirSync(path.dirname(backupPath), { recursive: true });
      fs.copyFileSync(destination, backupPath, fs.constants.COPYFILE_EXCL);
    }
    if (!target.exists || target.sha256 !== prior.sourceSha256) {
      const temp = `${destination}.spinon-pass26-pass09-tmp`;
      assert.ok(!fs.existsSync(temp), `기존 임시 파일 보존: ${temp}`);
      fs.writeFileSync(temp, bytes, { flag: 'wx' });
      fs.renameSync(temp, destination);
    }
    const actual = fs.readFileSync(destination);
    assert.equal(sha256(actual), prior.sourceSha256, `복사 후 hash 불일치: ${entry.route}`);
    copied.push({ route: entry.route, bytes: actual.length, sha256: prior.sourceSha256, changed: !target.exists || target.sha256 !== prior.sourceSha256, backedUp: target.exists && target.sha256 !== prior.sourceSha256 });
  }
  const report = { server, backup, routeCount: copied.length, copiedRouteCount: copied.filter((item) => item.changed).length, backedUpRouteCount: copied.filter((item) => item.backedUp).length, noDeletes: true, routes: copied };
  fs.writeFileSync(reportPaths.copy, `${JSON.stringify(report, null, 2)}\n`, { flag: 'wx' });
  process.stdout.write(`${JSON.stringify({ ...report, routes: undefined }, null, 2)}\n`);
} else {
  assert.ok(fs.existsSync(reportPaths.copy), 'verify 전에 copy를 실행해야 함');
  assert.ok(!fs.existsSync(reportPaths.verify), '기존 verification 보고서를 덮어쓰지 않음');
  const copy = JSON.parse(fs.readFileSync(reportPaths.copy, 'utf8'));
  const checked = [];
  for (const entry of sources) {
    const bytes = fs.readFileSync(entry.source);
    const expected = sha256(bytes);
    const localResponse = await fetch(`http://127.0.0.1:8768/spinon/${entry.route.split('/').map(encodeURIComponent).join('/')}`);
    assert.ok(localResponse.ok, `local HTTP 실패: ${entry.route} (${localResponse.status})`);
    const local = Buffer.from(await localResponse.arrayBuffer());
    assert.equal(sha256(local), expected, `local HTTP hash 불일치: ${entry.route}`);
    const remoteResponse = await fetch(new URL(entry.route.split('/').map(encodeURIComponent).join('/'), remoteBase));
    assert.ok(remoteResponse.ok, `Tailnet HTTP 실패: ${entry.route} (${remoteResponse.status})`);
    const remote = Buffer.from(await remoteResponse.arrayBuffer());
    assert.equal(sha256(remote), expected, `Tailnet HTTP hash 불일치: ${entry.route}`);
    checked.push({ route: entry.route, bytes: bytes.length, sha256: expected, localStatus: localResponse.status, remoteStatus: remoteResponse.status, verified: true });
  }
  const report = { server, backup: copy.backup, routeCount: checked.length, verifiedLocalCount: checked.filter((item) => item.localStatus === 200).length, verifiedTailnetCount: checked.filter((item) => item.remoteStatus === 200).length, noDeletes: true, routes: checked };
  fs.writeFileSync(reportPaths.verify, `${JSON.stringify(report, null, 2)}\n`, { flag: 'wx' });
  process.stdout.write(`${JSON.stringify({ ...report, routes: undefined }, null, 2)}\n`);
}
