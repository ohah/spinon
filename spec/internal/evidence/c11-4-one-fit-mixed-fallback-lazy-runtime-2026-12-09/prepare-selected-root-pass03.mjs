import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const evidenceDir = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(evidenceDir, '../../../..');
const buildRoot = path.join(repositoryRoot, 'build/spinon-tailnet-c11-4-one-fit-lazy-fallback-2026-12-09-pass03');
const selectedRoot = path.join(buildRoot, 'root');
const baseRef = 'origin/main';
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex');
const run = (command, args, options = {}) => execFileSync(command, args, { encoding: 'utf8', ...options }).trim();

if (existsSync(selectedRoot)) throw new Error(`생성할 문서 원본 디렉터리가 이미 있습니다: ${selectedRoot}`);
const head = run('git', ['rev-parse', 'HEAD']);
const baseHead = run('git', ['rev-parse', `${baseRef}^{commit}`]);
const headTree = run('git', ['rev-parse', 'HEAD^{tree}']);
const indexTree = run('git', ['write-tree']);
const baseTree = run('git', ['rev-parse', `${baseRef}^{tree}`]);
if (head !== baseHead || headTree !== baseTree || indexTree !== headTree) {
  throw new Error(`선택 원본 기준이 바뀌었습니다: HEAD=${head}, ${baseRef}=${baseHead}, indexTree=${indexTree}, HEADtree=${headTree}`);
}

mkdirSync(selectedRoot, { recursive: true });
const manifest = [];
const skippedWorkingEvidence = [];

function put(destination, source, bytes) {
  const target = path.resolve(selectedRoot, destination);
  if (!target.startsWith(`${selectedRoot}${path.sep}`)) throw new Error(`선택 디렉터리 밖 경로: ${destination}`);
  mkdirSync(path.dirname(target), { recursive: true });
  writeFileSync(target, bytes, { flag: 'wx' });
  manifest.push({ source, destination, bytes: bytes.length, sha256: hash(bytes) });
}

function committed(source, destination = source) {
  const bytes = execFileSync('git', ['show', `${baseRef}:${source}`], { maxBuffer: 64 * 1024 * 1024 });
  put(destination, `${baseRef}:${source}`, bytes);
}

function working(source, destination = source) {
  const absolute = path.join(repositoryRoot, source);
  const stat = lstatSync(absolute);
  if (!stat.isFile() || stat.isSymbolicLink()) throw new Error(`현재 작업 파일이 일반 파일이 아닙니다: ${source}`);
  put(destination, `working:${source}`, readFileSync(absolute));
}

function committedTree(sourcePrefix, destinationPrefix) {
  const listing = run('git', ['ls-tree', '-r', baseRef, '--', sourcePrefix]);
  const entries = listing ? listing.split('\n') : [];
  if (!entries.length) throw new Error(`기준 증거 디렉터리가 비어 있습니다: ${sourcePrefix}`);
  for (const line of entries) {
    const [mode] = line.split(' ');
    const pathPart = line.split('\t')[1];
    if (!['100644', '100755'].includes(mode) || !pathPart) throw new Error(`일반 파일이 아닌 기준 자료: ${line}`);
    const relative = pathPart.slice(sourcePrefix.length + 1);
    committed(pathPart, path.posix.join(destinationPrefix, relative));
  }
}

function workingTree(sourcePrefix, destinationPrefix) {
  const absoluteRoot = path.join(repositoryRoot, sourcePrefix);
  function walk(directory, relative = '') {
    for (const entry of readdirSync(directory).sort()) {
      const absolute = path.join(directory, entry);
      const next = relative ? `${relative}/${entry}` : entry;
      const stat = lstatSync(absolute);
      if (stat.isSymbolicLink()) throw new Error(`작업 증거에 심볼릭 링크가 있습니다: ${next}`);
      if (stat.isDirectory()) walk(absolute, next);
      else if (stat.isFile() && path.extname(entry).toLowerCase() === '.md') {
        working(path.posix.join(sourcePrefix, next), path.posix.join(destinationPrefix, next));
      } else if (stat.isFile()) {
        skippedWorkingEvidence.push(path.posix.join(sourcePrefix, next));
      }
      else throw new Error(`지원하지 않는 작업 증거 항목: ${next}`);
    }
  }
  walk(absoluteRoot);
}

committed('spec/0008-css-compatibility.md', '0008-css-compatibility.md');
committed('spec/internal/0059-c11-grid-layout.md', 'internal/0059-c11-grid-layout.md');
committed('spec/internal/0059-c11-grid-layout.md', 'spec/internal/0059-c11-grid-layout.md');
for (const asset of ['icon.svg', 'logo.svg', 'roadmap.svg']) committed(`spec/public/${asset}`, `public/${asset}`);

working('spec/STATUS.md', 'STATUS.md');
for (const file of [
  'plan/c11-4-one-fit-mixed-fallback-lazy-evaluation.md',
  'plan/c11-4-one-fit-mixed-fallback-lazy-evaluation-plan-review-20.md',
]) working(file);

const currentSourceEvidence = 'c11-4-one-fit-mixed-post-pr1410-current-source-runtime-2026-12-09';
committedTree(`spec/internal/evidence/${currentSourceEvidence}`, `spec/internal/evidence/${currentSourceEvidence}`);
committedTree(`spec/internal/evidence/${currentSourceEvidence}`, `internal/evidence/${currentSourceEvidence}`);

const taskEvidence = 'c11-4-one-fit-mixed-fallback-lazy-runtime-2026-12-09';
workingTree(`spec/internal/evidence/${taskEvidence}`, `spec/internal/evidence/${taskEvidence}`);
workingTree(`spec/internal/evidence/${taskEvidence}`, `internal/evidence/${taskEvidence}`);

const manifestPath = path.join(evidenceDir, 'selected-root-manifest-pass03.json');
writeFileSync(manifestPath, `${JSON.stringify({
  recordedAt: new Date().toISOString(),
  repositoryHead: head,
  repositoryTree: headTree,
  sourceTree: baseRef,
  selectedRoot,
  fileCount: manifest.length,
  skippedWorkingEvidence,
  files: manifest,
}, null, 2)}\n`, { flag: 'wx' });
console.log(JSON.stringify({ selectedRoot, repositoryHead: head, repositoryTree: headTree, fileCount: manifest.length, manifestPath }, null, 2));
