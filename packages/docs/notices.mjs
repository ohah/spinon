import { createHash } from 'node:crypto';
import { lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

// 저장소가 검토한 원문만 보관한다. 앱의 전이 의존성 목록과는 범위가 다르다.
const sources = [
  ['Taffy', 'vendor/taffy/LICENSE', 'taffy.txt'],
  ['parley_engine Apache', 'vendor/parley_engine/LICENSE-APACHE', 'parley-apache.txt'],
  ['parley_engine MIT', 'vendor/parley_engine/LICENSE-MIT', 'parley-mit.txt'],
  ['MarkupSafe', 'vendor/stylo/properties/vendored_python/markupsafe/LICENSE.txt', 'markupsafe.txt'],
  ['CSS 초기화 비교 자료', 'tests/fixtures/css/resets/LICENSES.txt', 'css-resets.txt'],
];

export function noticePath(source) {
  const match = sources.find(([, path]) => path === source);
  return match && 'notices/' + match[2];
}

function read(root, file) {
  const path = join(realpathSync(root), file);
  if (!lstatSync(path).isFile() || realpathSync(path) !== path)
    throw Error('고지 원문은 일반 파일이어야 합니다. ' + file);
  const bytes = readFileSync(path);
  if (!bytes.toString('utf8').trim()) throw Error('고지 원문이 비었습니다. ' + file);
  return bytes;
}

export function noticeSnapshot(root, version) {
  const snapshot = new Map();
  const files = sources.map(([name, source, file]) => {
    const bytes = read(root, source);
    snapshot.set(file, bytes);
    return { name, source, file, sizeBytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') };
  });
  snapshot.set('index.json', Buffer.from(JSON.stringify({ version, files }, null, 2) + '\n'));
  if (snapshot.size !== files.length + 1) throw Error('고지 원문의 출력 파일 이름이 중복됩니다.');
  return snapshot;
}

export function writeNotices(site, snapshot) {
  const folder = join(site, 'notices');
  mkdirSync(folder);
  for (const [name, bytes] of snapshot) writeFileSync(join(folder, name), bytes, { flag: 'wx' });
}

export function verifyNotices(site, snapshot) {
  if (readdirSync(join(site, 'notices')).length !== snapshot.size)
    throw Error('고지 파일 수가 일치하지 않습니다.');
  for (const [name, bytes] of snapshot) {
    if (!bytes.equals(read(site, 'notices/' + name))) throw Error('고지 자료가 달라졌습니다. ' + name);
  }
}
