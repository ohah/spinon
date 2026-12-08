import { createHash } from 'node:crypto';
import { copyFileSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const evidenceDir = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(evidenceDir, '../../../..');
const buildRoot = path.join(repositoryRoot, 'build/spinon-tailnet-c11-4-one-fit-lazy-fallback-2026-12-09-pass03');
const selectedRoot = path.join(buildRoot, 'root');
const siteRoot = path.join(buildRoot, 'site');
const names = [
  'c11-4-one-fit-mixed-post-pr1410-current-source-runtime-2026-12-09',
  'c11-4-one-fit-mixed-fallback-lazy-runtime-2026-12-09',
];
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex');
const copied = [];

function copyUnrendered(sourceRelative, destinationRelative) {
  const source = path.join(selectedRoot, sourceRelative);
  const sourceStat = lstatSync(source);
  if (sourceStat.isSymbolicLink()) throw new Error(`선택 원본에 심볼릭 링크가 있습니다: ${sourceRelative}`);
  if (sourceStat.isDirectory()) {
    const destination = path.join(siteRoot, destinationRelative);
    mkdirSync(destination, { recursive: true });
    for (const entry of readdirSync(source).sort()) {
      copyUnrendered(path.posix.join(sourceRelative, entry), path.posix.join(destinationRelative, entry));
    }
    return;
  }
  if (!sourceStat.isFile()) throw new Error(`지원하지 않는 증거 항목: ${sourceRelative}`);
  if (path.extname(sourceRelative).toLowerCase() === '.md') return;
  const bytes = readFileSync(source);
  const destination = path.join(siteRoot, destinationRelative);
  mkdirSync(path.dirname(destination), { recursive: true });
  copyFileSync(source, destination);
  if (hash(readFileSync(destination)) !== hash(bytes)) throw new Error(`복사한 증거 hash가 다릅니다: ${destinationRelative}`);
  copied.push({ source: sourceRelative, destination: destinationRelative, bytes: bytes.length, sha256: hash(bytes) });
}

function copyWorkingAsset(sourceRelative, destinationRelative) {
  const source = path.join(repositoryRoot, sourceRelative);
  const sourceStat = lstatSync(source);
  if (!sourceStat.isFile() || sourceStat.isSymbolicLink()) throw new Error(`현재 증거가 일반 파일이 아닙니다: ${sourceRelative}`);
  const bytes = readFileSync(source);
  const destination = path.join(siteRoot, destinationRelative);
  mkdirSync(path.dirname(destination), { recursive: true });
  copyFileSync(source, destination);
  if (hash(readFileSync(destination)) !== hash(bytes)) throw new Error(`작업 raw 자산 hash가 다릅니다: ${destinationRelative}`);
  copied.push({ source: `working:${sourceRelative}`, destination: destinationRelative, bytes: bytes.length, sha256: hash(bytes) });
}

for (const prefix of ['internal/evidence', 'spec/internal/evidence']) {
  const priorRoute = path.posix.join(prefix, names[0]);
  copyUnrendered(priorRoute, priorRoute);
}
const taskLog = `spec/internal/evidence/${names[1]}/one-fit-mixed-matrix-candidate.log`;
copyWorkingAsset(taskLog, `spec/internal/evidence/${names[1]}/one-fit-mixed-matrix-candidate.log`);
copyWorkingAsset(taskLog, `internal/evidence/${names[1]}/one-fit-mixed-matrix-candidate.log`);

const output = { recordedAt: new Date().toISOString(), buildRoot, copiedCount: copied.length, files: copied };
const manifestPath = path.join(evidenceDir, 'raw-evidence-assets-pass03.json');
writeFileSync(manifestPath, `${JSON.stringify(output, null, 2)}\n`, { flag: 'wx' });
console.log(JSON.stringify({ copiedCount: copied.length, manifestPath }, null, 2));
