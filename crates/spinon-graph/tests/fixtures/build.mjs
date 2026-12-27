// R15에 있는 그래프에서 출발하되 모든 콘텐츠 ID와 크기는 Node에서 직접 계산한다.
import { readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';

const doc = readFileSync(new URL('../../../../spec/internal/0013-r15-ota-chunk-compatibility.md', import.meta.url), 'utf8');
const graph = JSON.parse(doc.split('```json')[1].split('```')[0]);
const content = {
  'resource:feed-js': "import './shared.js'; export const detail = () => import('./feed-detail.js'); export const shared = () => import('./shared.js');",
  'resource:shared-js': "import './feed.js'; export const title = '공유';",
  'resource:feed-detail-js': "export const detail = '상세';",
  'resource:feed-css': '@import "./tokens.css"; @font-face {src: url("./body.woff2")} a {background: url("./cover.png")}',
  'resource:feed-tokens': ':root {color: teal}',
  'resource:font-body': 'font-bytes',
  'resource:cover': 'image-bytes',
  'resource:account-js': "import './shared.js'; export const account = '회원';",
};
graph.applicationId = 'net.example.app';
graph.runtimeId = 'runtime:fixture';
graph.snapshotId = 'snapshot:one';
graph.features.push({ id: 'account', entryChunkId: 'chunk:account' });
graph.chunks[0].dependencies.push({ kind: 'dynamic', specifier: './shared.js', chunkId: 'chunk:shared' });
graph.chunks[1].dependencies.push({ kind: 'static', specifier: './feed.js', chunkId: 'chunk:feed' });
graph.chunks.push({
  id: 'chunk:account', kind: 'entry', moduleFormat: 'esm', javascriptResourceId: 'resource:account-js',
  dependencies: [{ kind: 'static', specifier: './shared.js', chunkId: 'chunk:shared' }], resourceIds: [],
});
graph.resources[3].references.push({ kind: 'asset-url', resourceId: 'resource:cover' });
graph.resources.push({ id: 'resource:cover', kind: 'image', mediaType: 'image/png' },
  { id: 'resource:account-js', kind: 'javascript', mediaType: 'text/javascript' });
graph.objects = graph.resources.map(resource => {
  const value = content[resource.id];
  const id = 'sha256:' + createHash('sha256').update(value).digest('hex');
  resource.objectId = id;
  return { id, sizeBytes: Buffer.byteLength(value) };
});
writeFileSync(new URL('graph.json', import.meta.url), JSON.stringify({ graph, content }, null, 2) + '\n');
