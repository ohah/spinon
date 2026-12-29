import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { base, version } from '../../../../packages/docs/version-site.mjs';
import { noticeSnapshot } from '../../../../packages/docs/notices.mjs';
import { fileURLToPath } from 'node:url';

const read = name => readFileSync(new URL(name, import.meta.url));
const root = fileURLToPath(new URL('../../../../', import.meta.url));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const index = read('notices.json');
const { files } = JSON.parse(index);
assert.deepEqual(noticeSnapshot(root, version).get('index.json'), index);
const served = JSON.parse(read('chrome.json'));
assert.equal(served.version, version);
assert.equal(served.page, base + 'versions.html');
assert.equal(served.indexSha256, hash(index));
const shasum = read('originals.txt').toString().trim().split('\n');
const clicks = read('opened.txt').toString().trim().split('\n');
assert.equal(files.length, 5);
assert.equal(new Set(files.map(item => item.source)).size, 5);
assert.deepEqual(shasum, files.map(item => item.sha256 + '  ' + item.source));
assert.deepEqual(clicks, files.map(item => base + 'notices/' + item.file));
assert.deepEqual(served.rows, files.map(({ sizeBytes, sha256 }, i) =>
  ({ path: clicks[i], length: sizeBytes, sha256, status: 200 })));
console.log(version, '원본·고지 색인·Chrome 응답·링크', clicks.length, '건 일치');
