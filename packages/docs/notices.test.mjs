import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import test from 'node:test';
import { noticeSnapshot, writeNotices, verifyNotices } from './notices.mjs';
import { archiveAnchors, prepareLinks } from './repository-links.mjs';
import { base, version } from './version-site.mjs';

const expected = [
  ['vendor/taffy/LICENSE', 'taffy.txt'],
  ['vendor/parley_engine/LICENSE-APACHE', 'parley-apache.txt'],
  ['vendor/parley_engine/LICENSE-MIT', 'parley-mit.txt'],
  ['vendor/stylo/properties/vendored_python/markupsafe/LICENSE.txt', 'markupsafe.txt'],
  ['tests/fixtures/css/resets/LICENSES.txt', 'css-resets.txt'],
];

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'spinon-notices-'));
  t.after(() => rmSync(root, { recursive: true }));
  const site = join(root, 'site');
  mkdirSync(site);
  for (const [name] of expected) {
    const file = join(root, name);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, '원문 & <태그>\r\n' + name);
  }
  return { root, site, path: join(root, expected[0][0]) };
}

test('버전 문서만 각 고지의 보관본을 읽으며 원문·길이·해시와 경로가 일치한다', t => {
  const { root, site } = fixture(t);
  const snapshot = noticeSnapshot(root, version);
  writeNotices(site, snapshot);
  verifyNotices(site, noticeSnapshot(root, version));
  const index = JSON.parse(readFileSync(join(site, 'notices/index.json')));
  assert.equal(index.version, version);
  assert.equal(index.files.length, 5);
  for (const [source, file] of expected) {
    const bytes = readFileSync(join(root, source));
    const output = 'notices/' + file;
    assert.deepEqual(readFileSync(join(site, output)), bytes);
    const item = index.files.find(entry => entry.source === source);
    assert.equal(item.file, file);
    assert.ok(item.name.length > 0);
    assert.equal(item.sizeBytes, bytes.length);
    assert.equal(item.sha256, createHash('sha256').update(bytes).digest('hex'));
    const link = prefix => {
      const node = { type: 'link', url: '../' + source };
      const path = join(root, 'spec/versions.md');
      const href = prepareLinks(node, path, root).url;
      const anchor = { tagName: 'a', properties: { href } };
      archiveAnchors({ root, noticeBase: prefix })(anchor, { path });
      return anchor.properties.href;
    };
    assert.equal(link(), 'https://github.com/ohah/spinon/blob/main/' + source);
    assert.equal(link(base), base + output);
  }
  assert.throws(() => writeNotices(site, snapshot), { code: 'EEXIST' });
});

test('누락·공백·링크 원본이나 링크로 바꾼 폴더를 거부한다', t => {
  const { root, path } = fixture(t);
  const read = () => noticeSnapshot(root, version);
  unlinkSync(path);
  assert.throws(read);
  writeFileSync(path, ' \n');
  assert.throws(read);
  unlinkSync(path);
  symlinkSync(join(root, expected[1][0]), path);
  assert.throws(read);
  rmSync(dirname(path), { recursive: true });
  const folder = join(root, 'other');
  mkdirSync(folder);
  writeFileSync(join(folder, 'LICENSE'), '원본');
  symlinkSync(folder, dirname(path));
  assert.throws(read);
});

test('빌드 도중 원본 교체와 복사 후 원문·색인 누락, 링크와 파일 추가를 거부한다', t => {
  const { root, site, path } = fixture(t);
  const snapshot = noticeSnapshot(root, version);
  writeNotices(site, snapshot);
  writeFileSync(path, '변경');
  assert.throws(() => verifyNotices(site, noticeSnapshot(root, version)));
  const check = () => verifyNotices(site, snapshot);
  for (const name of ['taffy.txt', 'index.json']) {
    const file = join(site, 'notices', name);
    const bytes = readFileSync(file);
    writeFileSync(file, '{}');
    assert.throws(check);
    unlinkSync(file);
    assert.throws(check);
    const alt = join(root, name);
    writeFileSync(alt, bytes);
    symlinkSync(alt, file);
    assert.throws(check);
    unlinkSync(file);
    writeFileSync(file, bytes);
    check();
  }
  writeFileSync(join(site, 'notices', 'extra.txt'), '추가');
  assert.throws(check);
});
