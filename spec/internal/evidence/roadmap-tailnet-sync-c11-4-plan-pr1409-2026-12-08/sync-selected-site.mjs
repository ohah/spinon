import { execFileSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repositoryRoot = process.cwd();
const evidenceDir = path.dirname(fileURLToPath(import.meta.url));
const buildRoot = path.join(repositoryRoot, 'build/spinon-tailnet-c11-4-plan-pr1409-2026-12-08');
const siteRoot = path.join(buildRoot, 'site');
const previewRoot = '/Users/yoonhb/Library/Application Support/SpinonPreview';
const backupRoot = '/Users/yoonhb/Library/Application Support/SpinonPreviewBackups/roadmap-tailnet-sync-c11-4-plan-pr1409-2026-12-08';
const bases = ['http://127.0.0.1:8768/spinon', 'https://macstudio.tailed42f2.ts.net/spinon'];
const featureEvidence = 'c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-runtime-2026-12-08';
const precomparisonEvidence = 'c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14';
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex');
const run = (command, args) => execFileSync(command, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });

const requiredRoutes = [
  'roadmap.html',
  'STATUS.html',
  '0008-css-compatibility.html',
  'internal/0059-c11-grid-layout.html',
  'spec/internal/0059-c11-grid-layout.html',
  'plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.html',
  'plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-plan-review-pass03-20.html',
  'plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.html',
  'plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-20.html',
  'plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-pass02-20.html',
  `internal/evidence/${precomparisonEvidence}/README.html`,
  `internal/evidence/${precomparisonEvidence}/plan-pr-diff-review-30.html`,
  `internal/evidence/${precomparisonEvidence}/plan-state-sync-pr-diff-review-30.html`,
  `spec/internal/evidence/${precomparisonEvidence}/README.html`,
  `spec/internal/evidence/${precomparisonEvidence}/plan-pr-diff-review-30.html`,
  `spec/internal/evidence/${precomparisonEvidence}/plan-state-sync-pr-diff-review-30.html`,
  `internal/evidence/${featureEvidence}/README.html`,
  `internal/evidence/${featureEvidence}/implementation-runtime-review-20.html`,
  `internal/evidence/${featureEvidence}/pr-diff-review-30.html`,
  `internal/evidence/${featureEvidence}/source-revision.json`,
  `internal/evidence/${featureEvidence}/legacy-1920-runtime.log`,
  `spec/internal/evidence/${featureEvidence}/README.html`,
  `spec/internal/evidence/${featureEvidence}/implementation-runtime-review-20.html`,
  `spec/internal/evidence/${featureEvidence}/pr-diff-review-30.html`,
  `internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log`,
];

function allowed(relative) {
  return relative === 'roadmap.html'
    || relative === 'STATUS.html'
    || relative === '0008-css-compatibility.html'
    || relative === 'icon.svg'
    || relative === 'internal/0059-c11-grid-layout.html'
    || relative === 'spec/internal/0059-c11-grid-layout.html'
    || relative.startsWith('static/')
    || /^plan\/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum(?:-|\.)/.test(relative)
    || /^plan\/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto(?:-|\.)/.test(relative)
    || relative.startsWith(`internal/evidence/${precomparisonEvidence}/`)
    || relative.startsWith(`spec/internal/evidence/${precomparisonEvidence}/`)
    || relative.startsWith(`internal/evidence/${featureEvidence}/`)
    || relative.startsWith(`spec/internal/evidence/${featureEvidence}/`)
    || relative === 'internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log'
    || relative === 'spec/internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log';
}

function listFiles(directory, prefix = '') {
  const files = [];
  for (const entry of fs.readdirSync(directory).sort()) {
    const absolute = path.join(directory, entry);
    const relative = prefix ? `${prefix}/${entry}` : entry;
    const stat = fs.lstatSync(absolute);
    if (stat.isSymbolicLink()) throw new Error(`symlink in generated site: ${relative}`);
    if (stat.isDirectory()) files.push(...listFiles(absolute, relative));
    else if (stat.isFile()) files.push(relative);
    else throw new Error(`unsupported generated-site entry: ${relative}`);
  }
  return files;
}

function assertNoSymlinkParents(target) {
  const relative = path.relative(previewRoot, target);
  if (relative.startsWith('..') || path.isAbsolute(relative)) throw new Error(`target escapes preview root: ${target}`);
  let cursor = previewRoot;
  for (const part of relative.split(path.sep).slice(0, -1)) {
    cursor = path.join(cursor, part);
    if (!fs.existsSync(cursor)) continue;
    const stat = fs.lstatSync(cursor);
    if (!stat.isDirectory() || stat.isSymbolicLink()) throw new Error(`unsafe target parent: ${cursor}`);
  }
}

function openHandles(file) {
  try {
    return run('lsof', ['-t', file]).trim().split(/\s+/).filter(Boolean);
  } catch (error) {
    if (error.status === 1) return [];
    throw error;
  }
}

function writeAtomic(target, bytes) {
  const parent = path.dirname(target);
  fs.mkdirSync(parent, { recursive: true });
  assertNoSymlinkParents(target);
  const temporary = path.join(parent, `.${path.basename(target)}.sync-${process.pid}-${randomUUID()}.tmp`);
  const mode = fs.existsSync(target) ? fs.statSync(target).mode & 0o777 : 0o644;
  const fd = fs.openSync(temporary, 'wx', mode);
  try { fs.writeFileSync(fd, bytes); fs.fsyncSync(fd); } finally { fs.closeSync(fd); }
  fs.renameSync(temporary, target);
  const targetFd = fs.openSync(target, 'r');
  try { fs.fsyncSync(targetFd); } finally { fs.closeSync(targetFd); }
  const directoryFd = fs.openSync(parent, 'r');
  try { fs.fsyncSync(directoryFd); } finally { fs.closeSync(directoryFd); }
}

async function served(base, route) {
  const response = await fetch(`${base}/${route}`, { cache: 'no-store', headers: { 'cache-control': 'no-cache' } });
  const bytes = Buffer.from(await response.arrayBuffer());
  return { url: `${base}/${route}`, status: response.status, bytes: bytes.length, sha256: hash(bytes) };
}

function record(name, value) {
  fs.writeFileSync(path.join(evidenceDir, name), `${JSON.stringify(value, null, 2)}\n`, { flag: 'wx' });
}

if (fs.realpathSync(previewRoot) !== previewRoot) throw new Error('preview root resolved through an unexpected path');
if (!fs.statSync(siteRoot).isDirectory()) throw new Error(`selected site is missing: ${siteRoot}`);
const backend = JSON.parse(run('tailscale', ['status', '--json']));
if (backend.BackendState !== 'Running') throw new Error(`Tailscale backend is ${backend.BackendState}`);
const listenerLines = run('lsof', ['-nP', '-iTCP:8768', '-sTCP:LISTEN']).trim().split('\n');
if (listenerLines.length !== 2 || !listenerLines[1].includes('127.0.0.1:8768')) throw new Error(`unexpected preview listener: ${listenerLines.join(' | ')}`);
const serverPid = listenerLines[1].trim().split(/\s+/)[1];
const serverCommand = run('ps', ['-p', serverPid, '-o', 'command=']).trim();
if (!serverCommand.includes('tailnet-preview-server.mjs')) throw new Error(`unexpected preview process: ${serverCommand}`);
if (fs.existsSync(backupRoot)) throw new Error(`backup root already exists: ${backupRoot}`);

const outputFiles = listFiles(siteRoot).filter(allowed).sort();
for (const route of requiredRoutes) {
  if (route !== 'roadmap.html' && !outputFiles.includes(route)) throw new Error(`required route missing from selected site: ${route}`);
}
const sources = [
  { source: 'spec/public/roadmap.html', route: 'roadmap.html' },
  ...outputFiles.filter((route) => route !== 'roadmap.html').map((route) => ({ source: path.relative(repositoryRoot, path.join(siteRoot, route)), route, generated: true })),
];
const prepared = [];
const servedBefore = [];
for (const item of sources) {
  const sourcePath = path.resolve(repositoryRoot, item.source);
  const sourceStat = fs.lstatSync(sourcePath);
  if (!sourceStat.isFile() || sourceStat.isSymbolicLink()) throw new Error(`source is not a regular file: ${item.source}`);
  const sourceBytes = fs.readFileSync(sourcePath);
  const target = path.resolve(previewRoot, item.route);
  assertNoSymlinkParents(target);
  let oldBytes = null;
  if (fs.existsSync(target)) {
    const stat = fs.lstatSync(target);
    if (!stat.isFile() || stat.isSymbolicLink()) throw new Error(`unsafe target: ${item.route}`);
    oldBytes = fs.readFileSync(target);
  }
  const oldSha256 = oldBytes ? hash(oldBytes) : null;
  if (oldBytes && oldSha256 !== hash(sourceBytes)) {
    if (openHandles(target).length) throw new Error(`changed target has an open file handle: ${item.route}`);
    for (const base of bases) {
      const result = await served(base, item.route);
      if (result.status !== 200 || result.sha256 !== oldSha256) throw new Error(`preflight response mismatch: ${JSON.stringify(result)}`);
      servedBefore.push(result);
    }
  } else if (!oldBytes) {
    for (const base of bases) {
      const result = await served(base, item.route);
      if (result.status !== 404) throw new Error(`new route was not absent before sync: ${JSON.stringify(result)}`);
      servedBefore.push(result);
    }
  }
  prepared.push({ ...item, target, sourceBytes, sha256: hash(sourceBytes), oldBytes, oldSha256 });
}

record('preflight.json', {
  recordedAt: new Date().toISOString(),
  previewRoot,
  serverPid,
  serverCommand,
  tailscaleBackendState: backend.BackendState,
  pagesDeployment: 'not requested; unchanged',
  serverRestarted: false,
  sourceCount: prepared.length,
  servedBefore,
  files: prepared.map(({ source, route, sha256, oldSha256 }) => ({ source, route, sha256, oldSha256 })),
});

fs.mkdirSync(backupRoot, { recursive: true });
const backups = [];
for (const item of prepared) {
  if (!item.oldBytes || item.oldSha256 === item.sha256) continue;
  const backup = path.join(backupRoot, item.route);
  fs.mkdirSync(path.dirname(backup), { recursive: true });
  fs.copyFileSync(item.target, backup, fs.constants.COPYFILE_EXCL);
  const bytes = fs.readFileSync(backup);
  if (hash(bytes) !== item.oldSha256) throw new Error(`backup hash mismatch: ${item.route}`);
  backups.push({ route: item.route, bytes: bytes.length, sha256: hash(bytes) });
}

const changed = prepared.filter((item) => !item.oldBytes || item.oldSha256 !== item.sha256);
const applied = [];
try {
  for (const item of changed) {
    writeAtomic(item.target, item.sourceBytes);
    if (hash(fs.readFileSync(item.target)) !== item.sha256) throw new Error(`target hash mismatch: ${item.route}`);
    applied.push(item);
  }
  const verified = [];
  for (const item of prepared) {
    for (const base of bases) {
      const result = await served(base, item.route);
      if (result.status !== 200 || result.sha256 !== item.sha256) throw new Error(`served hash mismatch: ${JSON.stringify(result)}`);
      verified.push(result);
    }
  }
  record('copy-and-backup.json', {
    recordedAt: new Date().toISOString(),
    backupRoot,
    copiedFileCount: changed.length,
    unchangedFileCount: prepared.length - changed.length,
    backups,
    replacement: 'same-directory temp file, fsync, atomic rename',
    serverRestarted: false,
    pagesDeployment: 'not requested; unchanged',
  });
  record('served-verification.json', { recordedAt: new Date().toISOString(), routeCount: prepared.length, responses: verified });
  record('publication-summary.log', `${JSON.stringify({ copiedFileCount: changed.length, unchangedFileCount: prepared.length - changed.length, backupCount: backups.length, verifiedRouteCount: verified.length }, null, 2)}\n`);
  console.log(JSON.stringify({ copiedFileCount: changed.length, unchangedFileCount: prepared.length - changed.length, backupCount: backups.length, verifiedRouteCount: verified.length }, null, 2));
} catch (error) {
  for (const item of applied.reverse()) {
    if (item.oldBytes) writeAtomic(item.target, item.oldBytes);
    else fs.unlinkSync(item.target);
  }
  throw error;
}
