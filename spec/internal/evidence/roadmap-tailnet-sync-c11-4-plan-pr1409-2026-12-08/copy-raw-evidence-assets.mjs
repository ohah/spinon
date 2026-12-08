import { createHash } from 'node:crypto';
import { copyFileSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const evidenceDir = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(evidenceDir, '../../../..');
const buildRoot = path.join(repositoryRoot, 'build/spinon-tailnet-c11-4-plan-pr1409-2026-12-08');
const selectedRoot = path.join(buildRoot, 'root');
const siteRoot = path.join(buildRoot, 'site');
const evidenceNames = [
  'c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum-precomparison-2026-11-14',
  'c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-runtime-2026-12-08',
];
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex');
const copied = [];

function copyUnrendered(sourceRelative, destinationRelative) {
  const source = path.join(selectedRoot, sourceRelative);
  const sourceStat = lstatSync(source);
  if (sourceStat.isSymbolicLink()) throw new Error(`symlink in selected source: ${sourceRelative}`);
  if (sourceStat.isDirectory()) {
    const destination = path.join(siteRoot, destinationRelative);
    mkdirSync(destination, { recursive: true });
    for (const entry of readdirSync(source).sort()) {
      copyUnrendered(path.posix.join(sourceRelative, entry), path.posix.join(destinationRelative, entry));
    }
    return;
  }
  if (!sourceStat.isFile()) throw new Error(`unsupported source entry: ${sourceRelative}`);
  if (path.extname(sourceRelative).toLowerCase() === '.md') return;
  const sourceBytes = readFileSync(source);
  const destination = path.join(siteRoot, destinationRelative);
  mkdirSync(path.dirname(destination), { recursive: true });
  copyFileSync(source, destination);
  if (hash(readFileSync(destination)) !== hash(sourceBytes)) throw new Error(`copied asset hash mismatch: ${destinationRelative}`);
  copied.push({ source: sourceRelative, destination: destinationRelative, bytes: sourceBytes.length, sha256: hash(sourceBytes) });
}

for (const prefix of ['internal/evidence', 'spec/internal/evidence']) {
  for (const evidenceName of evidenceNames) {
    const base = path.posix.join(prefix, evidenceName);
    copyUnrendered(base, base);
  }
}
const baseline = 'internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log';
copyUnrendered(baseline, baseline);
copyUnrendered(baseline.replace('internal/', 'spec/internal/'), baseline.replace('internal/', 'spec/internal/'));
const output = { buildRoot, copiedCount: copied.length, copied };
writeFileSync(path.join(evidenceDir, 'raw-evidence-assets.json'), `${JSON.stringify(output, null, 2)}\n`, { flag: 'wx' });
console.log(JSON.stringify({ buildRoot, copiedCount: copied.length }, null, 2));
