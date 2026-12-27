import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';

const { graph: initial, content } = JSON.parse(readFileSync(new URL('graph.json', import.meta.url)));
const files = {};
const add = text => {
  const id = 'sha256:' + createHash('sha256').update(text).digest('hex');
  files[id] = text;
  return { id, sizeBytes: Buffer.byteLength(text) };
};
for (const value of Object.values(content)) add(value);
// 피드와 공유 청크의 순환을 제거해서 피드 전용 자원과 공유 JS의 변화를 구분한다.
const setup = { '/chunks/1/dependencies': [] };
function edit(graph, patch) {
  const result = structuredClone(graph);
  for (const [path, value] of Object.entries(patch)) {
    const keys = path.slice(1).split('/');
    const last = keys.pop();
    keys.reduce((o, k) => o[k], result)[last] = value;
  }
  return result;
}
const base = edit(initial, setup);

// 독립 판정은 각 기능에서 출발해 방문한 노드와 순서가 있는 참조를 기록한다.
function closure(graph, id) {
  const feature = graph.features.find(f => f.id === id);
  if (!feature) return null;
  const nodes = new Map();
  function visit(type, key) {
    const name = type + '/' + key;
    if (nodes.has(name)) return;
    const { mediaType, ...item } = graph[type].find(v => v.id === key);
    nodes.set(name, item);
    if (type === 'chunks') {
      visit('resources', item.javascriptResourceId);
      item.dependencies.forEach(e => visit('chunks', e.chunkId));
      item.resourceIds.forEach(r => visit('resources', r));
    } else {
      item.references?.forEach(e => visit('resources', e.resourceId));
    }
  }
  visit('chunks', feature.entryChunkId);
  return JSON.stringify([feature, [...nodes].sort(([a], [b]) => a.localeCompare(b))]);
}

const cases = [];
function sample(label, patch, expected) {
  const next = edit(base, patch);
  const ids = new Set([...base.features, ...next.features].map(f => f.id));
  const affected = [...ids].filter(id => closure(base, id) !== closure(next, id)).sort();
  if (affected.join() !== expected) throw Error(label + '의 예상값이 다릅니다');
  const added = next.objects.map(o => o.id).filter(id => !base.objects.some(o => o.id === id)).sort();
  cases.push({ label, patch, affected, added });
}

sample('동일', {}, '');
sample('진단 MIME', { '/resources/0/mediaType': 'application/javascript' }, '');
sample('인벤토리 순서', { '/chunks': base.chunks.toReversed() }, '');
sample('종류', { '/chunks/3/dependencies/0/kind': 'dynamic' }, 'account');
sample('지정자', { '/chunks/3/dependencies/0/specifier': './else.js' }, 'account');
sample('대상', { '/chunks/3/dependencies/0/chunkId': 'chunk:feed' }, 'account');
sample('의존 순서', { '/chunks/0/dependencies': base.chunks[0].dependencies.toReversed() }, 'feed');
sample('자원 순서', { '/resources/3/references': base.resources[3].references.toReversed() }, 'feed');
sample('순환 추가', { '/chunks/1/dependencies': initial.chunks[1].dependencies }, 'account,feed');
sample('기능 삭제와 추가', { '/features/1/id': 'profile' }, 'account,profile');
sample('기능 추가', { '/features': [...base.features, { id: 'copy', entryChunkId: 'chunk:feed' }] }, 'copy');
sample('기존 객체 공유', {
  '/resources/6/objectId': base.resources[5].objectId,
  '/objects': base.objects.filter((_, i) => i !== 6),
}, 'feed');
for (const [i, resource] of base.resources.entries()) {
  const next = add(content[resource.id] + ' 수정');
  sample(resource.id, { ['/resources/' + i + '/objectId']: next.id, ['/objects/' + i]: next },
    i === 1 ? 'account,feed' : i === 7 ? 'account' : 'feed');
}

writeFileSync(new URL('changes.json', import.meta.url),
  JSON.stringify({ setup, files, cases }, null, 2) + '\n');
