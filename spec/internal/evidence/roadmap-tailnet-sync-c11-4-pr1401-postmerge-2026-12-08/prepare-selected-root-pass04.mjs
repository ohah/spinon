import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const evidenceDir = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(evidenceDir, '../../../..');
const buildRoot = path.join(repositoryRoot, 'build/spinon-tailnet-c11-4-px-minus-percent-pass04-2026-12-08');
const selectedRoot = path.join(buildRoot, 'root');
if (existsSync(selectedRoot)) throw new Error(`generated root already exists: ${selectedRoot}`);
mkdirSync(selectedRoot, { recursive: true });

const manifest = [];
function copyFile(sourceRelative, destinationRelative) {
  const source = path.join(repositoryRoot, sourceRelative);
  const sourceStat = lstatSync(source);
  if (!sourceStat.isFile() || sourceStat.isSymbolicLink()) throw new Error(`source is not a regular file: ${sourceRelative}`);
  const destination = path.join(selectedRoot, destinationRelative);
  if (!destination.startsWith(selectedRoot + path.sep)) throw new Error(`destination escapes selected root: ${destinationRelative}`);
  mkdirSync(path.dirname(destination), { recursive: true });
  copyFileSync(source, destination);
  const bytes = readFileSync(destination);
  manifest.push({ source: sourceRelative, destination: destinationRelative, bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') });
}

function copyTree(sourceRelative, destinationRelative) {
  const source = path.join(repositoryRoot, sourceRelative);
  const sourceStat = lstatSync(source);
  if (!sourceStat.isDirectory() || sourceStat.isSymbolicLink()) throw new Error(`source is not a regular directory: ${sourceRelative}`);
  for (const entry of readdirSync(source).sort()) {
    const childSource = path.join(source, entry);
    const childRelative = path.join(sourceRelative, entry);
    const childDestination = path.join(destinationRelative, entry);
    const stat = lstatSync(childSource);
    if (stat.isSymbolicLink()) throw new Error(`symlink is not allowed in selected source: ${childRelative}`);
    if (stat.isDirectory()) copyTree(childRelative, childDestination);
    else if (stat.isFile()) copyFile(childRelative, childDestination);
    else throw new Error(`unsupported selected source entry: ${childRelative}`);
  }
}

const files = [
  ['spec/STATUS.md', 'STATUS.md'],
  ['spec/0008-css-compatibility.md', '0008-css-compatibility.md'],
  ['spec/internal/0059-c11-grid-layout.md', 'internal/0059-c11-grid-layout.md'],
  ['spec/internal/0059-c11-grid-layout.md', 'spec/internal/0059-c11-grid-layout.md'],
  ['plan/c11-4-grid-track-sizing.md', 'plan/c11-4-grid-track-sizing.md'],
  ['plan/c11-4-grid-track-sizing-plan-review-pass04-20.md', 'plan/c11-4-grid-track-sizing-plan-review-pass04-20.md'],
  ['plan/c11-4-grid-track-sizing-plan-review-pass05-20.md', 'plan/c11-4-grid-track-sizing-plan-review-pass05-20.md'],
  ['plan/c11-4-root-html-fit-content-calc-length-minus-percentage.md', 'plan/c11-4-root-html-fit-content-calc-length-minus-percentage.md'],
  ['plan/c11-4-root-html-fit-content-calc-length-minus-percentage-plan-review-pass04-20.md', 'plan/c11-4-root-html-fit-content-calc-length-minus-percentage-plan-review-pass04-20.md'],
  ['plan/c11-4-root-html-fit-content-calc-length-minus-percentage-plan-review-pass05-20.md', 'plan/c11-4-root-html-fit-content-calc-length-minus-percentage-plan-review-pass05-20.md'],
  ['spec/public/icon.svg', 'public/icon.svg'],
  ['spec/public/logo.svg', 'public/logo.svg'],
  ['spec/public/roadmap.svg', 'public/roadmap.svg'],
];
for (const [source, destination] of files) copyFile(source, destination);

const evidenceDirectories = [
  'c11-4-root-html-fit-content-calc-length-minus-percentage-precomparison-2026-12-08',
  'c11-4-root-html-fit-content-calc-length-minus-percentage-runtime-2026-12-08',
];
for (const name of evidenceDirectories) {
  const source = `spec/internal/evidence/${name}`;
  copyTree(source, `internal/evidence/${name}`);
  copyTree(source, `spec/internal/evidence/${name}`);
}

const manifestPath = path.join(evidenceDir, 'selected-root-manifest-pass04.json');
writeFileSync(manifestPath, `${JSON.stringify({ selectedRoot, sources: manifest }, null, 2)}\n`, { flag: 'wx' });
console.log(JSON.stringify({ selectedRoot, fileCount: manifest.length, manifestPath }, null, 2));
