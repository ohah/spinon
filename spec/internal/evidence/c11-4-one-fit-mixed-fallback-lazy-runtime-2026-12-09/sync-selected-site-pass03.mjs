import { createHash, randomUUID } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, fsyncSync, lstatSync, mkdirSync, openSync, closeSync, readFileSync, readdirSync, realpathSync, renameSync, statSync, unlinkSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const evidenceDir = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(evidenceDir, '../../../..');
const buildRoot = path.join(repositoryRoot, 'build/spinon-tailnet-c11-4-one-fit-lazy-fallback-2026-12-09-pass03');
const siteRoot = path.join(buildRoot, 'site');
const previewRoot = '/Users/yoonhb/Library/Application Support/SpinonPreview';
const backupRoot = '/Users/yoonhb/Library/Application Support/SpinonPreviewBackups/c11-4-one-fit-lazy-fallback-2026-12-09-pass03';
const bases = ['http://127.0.0.1:8768/spinon', 'https://macstudio.tailed42f2.ts.net/spinon'];
const currentSource = 'c11-4-one-fit-mixed-post-pr1410-current-source-runtime-2026-12-09';
const taskEvidence = 'c11-4-one-fit-mixed-fallback-lazy-runtime-2026-12-09';
const selectedManifestPath = path.join(evidenceDir, 'selected-root-manifest-pass03.json');
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex');
const run = (command, args) => execFileSync(command, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();

const requiredRoutes = [
  'roadmap.html',
  'STATUS.html',
  '0008-css-compatibility.html',
  'internal/0059-c11-grid-layout.html',
  'spec/internal/0059-c11-grid-layout.html',
  'plan/c11-4-one-fit-mixed-fallback-lazy-evaluation.html',
  'plan/c11-4-one-fit-mixed-fallback-lazy-evaluation-plan-review-20.html',
  `internal/evidence/${currentSource}/README.html`,
  `spec/internal/evidence/${currentSource}/README.html`,
  `internal/evidence/${taskEvidence}/README.html`,
  `internal/evidence/${taskEvidence}/implementation-runtime-review-20.html`,
  `internal/evidence/${taskEvidence}/pr-diff-review-30.html`,
  `spec/internal/evidence/${taskEvidence}/README.html`,
  `spec/internal/evidence/${taskEvidence}/implementation-runtime-review-20.html`,
  `spec/internal/evidence/${taskEvidence}/pr-diff-review-30.html`,
  `spec/internal/evidence/${taskEvidence}/one-fit-mixed-matrix-candidate.log`,
];

function allowed(relative) {
  return relative === 'roadmap.html'
    || relative === 'STATUS.html'
    || relative === '0008-css-compatibility.html'
    || relative === 'icon.svg'
    || relative === 'logo.svg'
    || relative === 'roadmap.svg'
    || relative === 'internal/0059-c11-grid-layout.html'
    || relative === 'spec/internal/0059-c11-grid-layout.html'
    || relative.startsWith('static/')
    || relative.startsWith('plan/c11-4-one-fit-mixed-fallback-lazy-evaluation')
    || relative.startsWith(`internal/evidence/${currentSource}/`)
    || relative.startsWith(`spec/internal/evidence/${currentSource}/`)
    || relative.startsWith(`internal/evidence/${taskEvidence}/`)
    || relative.startsWith(`spec/internal/evidence/${taskEvidence}/`);
}

function listFiles(directory, prefix = '') {
  const files = [];
  for (const entry of readdirSync(directory).sort()) {
    const absolute = path.join(directory, entry);
    const relative = prefix ? `${prefix}/${entry}` : entry;
    const stat = lstatSync(absolute);
    if (stat.isSymbolicLink()) throw new Error(`생성된 사이트에 심볼릭 링크가 있습니다: ${relative}`);
    if (stat.isDirectory()) files.push(...listFiles(absolute, relative));
    else if (stat.isFile()) files.push(relative);
    else throw new Error(`지원하지 않는 생성 사이트 항목: ${relative}`);
  }
  return files;
}

function assertSafeTarget(target) {
  const relative = path.relative(previewRoot, target);
  if (relative.startsWith('..') || path.isAbsolute(relative)) throw new Error(`미리보기 경로 밖 대상입니다: ${target}`);
  let cursor = previewRoot;
  for (const part of relative.split(path.sep).slice(0, -1)) {
    cursor = path.join(cursor, part);
    if (!existsSync(cursor)) continue;
    const stat = lstatSync(cursor);
    if (!stat.isDirectory() || stat.isSymbolicLink()) throw new Error(`안전하지 않은 대상 상위 경로: ${cursor}`);
  }
}

function openHandles(file) {
  try {
    return run('lsof', ['-t', file]).split(/\s+/).filter(Boolean);
  } catch (error) {
    if (error.status === 1) return [];
    throw error;
  }
}

function writeAtomic(target, bytes) {
  const parent = path.dirname(target);
  mkdirSync(parent, { recursive: true });
  assertSafeTarget(target);
  const temporary = path.join(parent, `.${path.basename(target)}.sync-${process.pid}-${randomUUID()}.tmp`);
  const mode = existsSync(target) ? statSync(target).mode & 0o777 : 0o644;
  const fd = openSync(temporary, 'wx', mode);
  try {
    writeFileSync(fd, bytes);
    fsyncSync(fd);
  } finally {
    closeSync(fd);
  }
  renameSync(temporary, target);
  const fileFd = openSync(target, 'r');
  try { fsyncSync(fileFd); } finally { closeSync(fileFd); }
  const directoryFd = openSync(parent, 'r');
  try { fsyncSync(directoryFd); } finally { closeSync(directoryFd); }
}

async function served(base, route) {
  const response = await fetch(`${base}/${route}`, { cache: 'no-store', headers: { 'cache-control': 'no-cache' } });
  const bytes = Buffer.from(await response.arrayBuffer());
  return { url: `${base}/${route}`, status: response.status, bytes: bytes.length, sha256: hash(bytes) };
}

function record(name, value) {
  writeFileSync(path.join(evidenceDir, name), `${JSON.stringify(value, null, 2)}\n`, { flag: 'wx' });
}

if (realpathSync(previewRoot) !== previewRoot) throw new Error('Tailnet 미리보기 경로가 예상 밖 realpath로 해석됩니다.');
if (!statSync(siteRoot).isDirectory()) throw new Error(`선택한 생성 사이트가 없습니다: ${siteRoot}`);
if (existsSync(backupRoot)) throw new Error(`백업 경로가 이미 있습니다: ${backupRoot}`);
const selectedManifestBytes = readFileSync(selectedManifestPath);
const selectedManifest = JSON.parse(selectedManifestBytes);
const selectedHead = run('git', ['rev-parse', 'HEAD']);
const selectedBaseHead = run('git', ['rev-parse', 'origin/main^{commit}']);
const selectedHeadTree = run('git', ['rev-parse', 'HEAD^{tree}']);
const selectedIndexTree = run('git', ['write-tree']);
if (selectedManifest.repositoryHead !== selectedHead || selectedHead !== selectedBaseHead || selectedIndexTree !== selectedHeadTree) {
  throw new Error(`선택 문서 기준이 바뀌었습니다: manifest=${selectedManifest.repositoryHead}, HEAD=${selectedHead}, origin/main=${selectedBaseHead}, indexTree=${selectedIndexTree}`);
}
for (const entry of selectedManifest.files) {
  if (!entry.source.startsWith('working:')) continue;
  const source = path.join(repositoryRoot, entry.source.slice('working:'.length));
  if (hash(readFileSync(source)) !== entry.sha256) throw new Error(`선택 문서가 생성 뒤 바뀌었습니다: ${entry.source}`);
}

const tailnet = JSON.parse(run('tailscale', ['status', '--json']));
if (tailnet.BackendState !== 'Running') throw new Error(`Tailscale 상태가 Running이 아닙니다: ${tailnet.BackendState}`);
const listener = run('lsof', ['-nP', '-iTCP:8768', '-sTCP:LISTEN']).split('\n');
if (listener.length !== 2 || !listener[1].includes('127.0.0.1:8768')) throw new Error(`예상한 localhost 미리보기 listener가 아닙니다: ${listener.join(' | ')}`);
const serverPid = listener[1].trim().split(/\s+/)[1];
const serverCommand = run('ps', ['-p', serverPid, '-o', 'command=']);
if (!serverCommand.includes('tailnet-preview-server.mjs')) throw new Error(`예상하지 않은 미리보기 프로세스입니다: ${serverCommand}`);

const roadmap = path.join(repositoryRoot, 'spec/public/roadmap.html');
const roadmapTarget = path.join(siteRoot, 'roadmap.html');
mkdirSync(path.dirname(roadmapTarget), { recursive: true });
copyFileSync(roadmap, roadmapTarget);

const files = listFiles(siteRoot).filter(allowed).sort();
for (const route of requiredRoutes) {
  if (!files.includes(route)) throw new Error(`생성 사이트에 필요한 경로가 없습니다: ${route}`);
}

const prepared = [];
const servedBefore = [];
for (const route of files) {
  const source = path.join(siteRoot, route);
  const stat = lstatSync(source);
  if (!stat.isFile() || stat.isSymbolicLink()) throw new Error(`생성 원본이 일반 파일이 아닙니다: ${route}`);
  const sourceBytes = readFileSync(source);
  const target = path.resolve(previewRoot, route);
  assertSafeTarget(target);
  let oldBytes = null;
  if (existsSync(target)) {
    const targetStat = lstatSync(target);
    if (!targetStat.isFile() || targetStat.isSymbolicLink()) throw new Error(`미리보기 대상이 일반 파일이 아닙니다: ${route}`);
    oldBytes = readFileSync(target);
  }
  const oldSha256 = oldBytes ? hash(oldBytes) : null;
  if (oldBytes && oldSha256 !== hash(sourceBytes)) {
    if (openHandles(target).length) throw new Error(`갱신할 파일을 사용 중인 프로세스가 있습니다: ${route}`);
    for (const base of bases) {
      const result = await served(base, route);
      if (result.status !== 200 || result.sha256 !== oldSha256) throw new Error(`갱신 전 응답이 기존 파일과 다릅니다: ${JSON.stringify(result)}`);
      servedBefore.push(result);
    }
  } else if (!oldBytes) {
    for (const base of bases) {
      const result = await served(base, route);
      if (result.status !== 404) throw new Error(`새 경로가 동기화 전에 없어야 합니다: ${JSON.stringify(result)}`);
      servedBefore.push(result);
    }
  }
  prepared.push({ route, target, sourceBytes, sha256: hash(sourceBytes), oldBytes, oldSha256 });
}

  record('preflight-pass03.json', {
  recordedAt: new Date().toISOString(),
  previewRoot,
  backupRoot,
  serverPid,
  serverCommand,
  tailscaleBackendState: tailnet.BackendState,
  selectedRootManifestSha256: hash(selectedManifestBytes),
  pagesDeployment: '실행하지 않음',
  serverRestarted: false,
  sourceCount: prepared.length,
  servedBefore,
  files: prepared.map(({ route, sha256, oldSha256 }) => ({ route, sha256, oldSha256 })),
});

mkdirSync(backupRoot, { recursive: true });
const backups = [];
for (const item of prepared) {
  if (!item.oldBytes || item.oldSha256 === item.sha256) continue;
  const backup = path.join(backupRoot, item.route);
  mkdirSync(path.dirname(backup), { recursive: true });
  writeFileSync(backup, item.oldBytes, { flag: 'wx' });
  if (hash(readFileSync(backup)) !== item.oldSha256) throw new Error(`기존 파일 백업 hash가 다릅니다: ${item.route}`);
  backups.push({ route: item.route, bytes: item.oldBytes.length, sha256: item.oldSha256 });
}

const changed = prepared.filter((item) => !item.oldBytes || item.oldSha256 !== item.sha256);
const applied = [];
try {
  for (const item of changed) {
    writeAtomic(item.target, item.sourceBytes);
    if (hash(readFileSync(item.target)) !== item.sha256) throw new Error(`갱신된 파일 hash가 다릅니다: ${item.route}`);
    applied.push(item);
  }
  const verified = [];
  for (const item of prepared) {
    for (const base of bases) {
      const result = await served(base, item.route);
      if (result.status !== 200 || result.sha256 !== item.sha256) throw new Error(`서비스 응답 hash가 선택 원본과 다릅니다: ${JSON.stringify(result)}`);
      verified.push(result);
    }
  }
  record('copy-and-backup-pass03.json', {
    recordedAt: new Date().toISOString(),
    backupRoot,
    copiedFileCount: changed.length,
    unchangedFileCount: prepared.length - changed.length,
    backups,
    replacement: '같은 디렉터리 임시 파일, fsync, 원자 rename',
    serverRestarted: false,
    pagesDeployment: '실행하지 않음',
  });
  record('served-verification-pass03.json', { recordedAt: new Date().toISOString(), routeCount: prepared.length, responses: verified });
  record('publication-summary-pass03.log', `${JSON.stringify({ copiedFileCount: changed.length, unchangedFileCount: prepared.length - changed.length, backupCount: backups.length, verifiedRouteCount: verified.length }, null, 2)}\n`);
  console.log(JSON.stringify({ copiedFileCount: changed.length, unchangedFileCount: prepared.length - changed.length, backupCount: backups.length, verifiedRouteCount: verified.length }, null, 2));
} catch (error) {
  for (const item of applied.reverse()) {
    if (item.oldBytes) writeAtomic(item.target, item.oldBytes);
    else unlinkSync(item.target);
  }
  throw error;
}
