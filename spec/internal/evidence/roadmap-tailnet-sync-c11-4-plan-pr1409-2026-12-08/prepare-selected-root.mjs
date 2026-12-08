import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const evidenceDir = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(evidenceDir, '../../../..');
const buildRoot = path.join(repositoryRoot, 'build/spinon-tailnet-c11-4-plan-pr1409-2026-12-08');
const selectedRoot = path.join(buildRoot, 'root');
if (existsSync(selectedRoot)) throw new Error(`generated root already exists: ${selectedRoot}`);
mkdirSync(selectedRoot, { recursive: true });
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex');
const manifest = [];

function copyBytes(source, destination, bytes) {
  const target = path.resolve(selectedRoot, destination);
  if (!target.startsWith(`${selectedRoot}${path.sep}`)) throw new Error(`destination escapes selected root: ${destination}`);
  mkdirSync(path.dirname(target), { recursive: true });
  writeFileSync(target, bytes, { flag: 'wx' });
  manifest.push({ source, destination, bytes: bytes.length, sha256: hash(bytes) });
}

function copyCommitted(source, destination) {
  const bytes = execFileSync('git', ['show', `HEAD:${source}`], { maxBuffer: 64 * 1024 * 1024 });
  copyBytes(source, destination, bytes);
}

function copyWorking(source, destination) {
  const absolute = path.join(repositoryRoot, source);
  const stat = lstatSync(absolute);
  if (!stat.isFile() || stat.isSymbolicLink()) throw new Error(`source is not a regular file: ${source}`);
  copyBytes(source, destination, readFileSync(absolute));
}

function copyCommittedTree(sourcePrefix, destinationPrefix) {
  const listing = execFileSync('git', ['ls-tree', '-r', '--name-only', 'HEAD', '--', sourcePrefix], { encoding: 'utf8' });
  const sources = listing.split('\n').filter(Boolean);
  if (!sources.length) throw new Error(`committed source tree is empty: ${sourcePrefix}`);
  for (const source of sources) {
    const relative = source.slice(sourcePrefix.length + 1);
    copyCommitted(source, path.posix.join(destinationPrefix, relative));
  }
}

copyCommitted('spec/STATUS.md', 'STATUS.md');
copyCommitted('spec/0008-css-compatibility.md', '0008-css-compatibility.md');
copyCommitted('spec/internal/0059-c11-grid-layout.md', 'internal/0059-c11-grid-layout.md');
copyCommitted('spec/internal/0059-c11-grid-layout.md', 'spec/internal/0059-c11-grid-layout.md');
copyCommitted('plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.md', 'plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.md');
copyCommitted('plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-plan-review-pass03-20.md', 'plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-plan-review-pass03-20.md');
copyCommitted('plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md', 'plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md');
copyCommitted('plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-20.md', 'plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-20.md');
copyCommitted('plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-pass02-20.md', 'plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-plan-review-pass02-20.md');
for (const asset of ['icon.svg', 'logo.svg', 'roadmap.svg']) copyCommitted(`spec/public/${asset}`, `public/${asset}`);
const precomparison = 'c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14';
copyCommittedTree(`spec/internal/evidence/${precomparison}`, `internal/evidence/${precomparison}`);
copyCommittedTree(`spec/internal/evidence/${precomparison}`, `spec/internal/evidence/${precomparison}`);
const featureEvidence = 'c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-runtime-2026-12-08';
copyCommittedTree(`spec/internal/evidence/${featureEvidence}`, `internal/evidence/${featureEvidence}`);
copyCommittedTree(`spec/internal/evidence/${featureEvidence}`, `spec/internal/evidence/${featureEvidence}`);
copyCommitted(
  'spec/internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log',
  'internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log',
);
copyCommitted(
  'spec/internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log',
  'spec/internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log',
);

const manifestPath = path.join(evidenceDir, 'selected-root-manifest.json');
writeFileSync(manifestPath, `${JSON.stringify({ repositoryHead: execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(), selectedRoot, sources: manifest }, null, 2)}\n`, { flag: 'wx' });
console.log(JSON.stringify({ selectedRoot, fileCount: manifest.length, manifestPath }, null, 2));
