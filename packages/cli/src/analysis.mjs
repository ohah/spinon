import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const kinds = ['javascript', 'stylesheet', 'font', 'image', 'sourceMap', 'html'];

export function analysis({ bundler, platform, mode, files, bundleMs, writeMs }) {
  if (!['vite', 'rspack'].includes(bundler) || !['web', 'android', 'ios'].includes(platform)
    || !['development', 'production'].includes(mode) ||
    ![bundleMs, writeMs].every(ms => Number.isFinite(ms) && ms >= 0)) {
    throw new TypeError('빌드 대상과 단계 시간을 확인하세요.');
  }
  const totals = Object.fromEntries(kinds.map(kind => [kind, { count: 0, bytes: 0 }]));
  const names = new Set();
  let bytes = 0;
  const entries = files.map(file => {
    const { name, kind, bytes: size, sha256 } = file;
    if (!kinds.includes(kind) || typeof name !== 'string' || !name || names.has(name)
      || !Number.isSafeInteger(size) || size < 0 || !Number.isSafeInteger(bytes + size)
      || typeof sha256 !== 'string' || !/^[0-9a-f]{64}$/.test(sha256)) {
      throw new TypeError('분석 파일의 이름·종류·크기·해시를 확인하세요.');
    }
    names.add(name);
    totals[kind].count++;
    totals[kind].bytes += size;
    bytes += size;
    return { name, kind, bytes: size, sha256 };
  });
  return { schemaVersion: 1, bundler, platform, mode, files: entries, totals, bytes,
    stages: { bundleMs, writeMs } };
}

export function saveAnalysis(out, report, bundleMs, writeMs) {
  const types = { 'app.js': 'javascript', 'app.js.map': 'sourceMap', 'index.html': 'html' };
  const files = report.files.map(f => ({ ...f, kind: types[f.name] }));
  const result = analysis({ ...report, files, bundleMs, writeMs });
  writeFileSync(join(out, 'analysis.json'), JSON.stringify(result, null, 2) + '\n', { flag: 'wx' });
  return result;
}
