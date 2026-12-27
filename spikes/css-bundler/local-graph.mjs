import { createHash } from 'node:crypto';
import { lstat, mkdir, readFile, realpath, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { assertC02ResourceGraphJoin } from './resource-graph-join.mjs';

const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const limit = 64 * 1024 * 1024;

function identity(value) {
  if (typeof value !== 'string' || !value || value.trim() !== value ||
      /\p{Cc}/u.test(value) || Buffer.byteLength(value) > 4096) {
    throw new Error('로컬 그래프의 대상 식별자가 잘못됐습니다.');
  }
  return value;
}

// 같은 빌드의 임시 출력이 정리되기 전에 원본 바이트를 보존한다.
export async function captureLocalGraph(join, output, host) {
  assertC02ResourceGraphJoin(join);
  const root = await realpath(output);
  const files = new Map();
  const resources = [];
  let total = 0;
  const references = new Map();
  for (const edge of join.resourceEdges) {
    if (edge.conditions != null) throw new Error('조건부 CSS 참조는 이 본문으로 내보낼 수 없습니다.');
    if (!references.has(edge.fromResourceId)) references.set(edge.fromResourceId, []);
    references.get(edge.fromResourceId).push({ kind: edge.kind, resourceId: edge.toResourceId });
  }
  for (const resource of join.resources) {
    const { id, kind, mediaType, outputPath, sha256 } = resource;
    const file = path.join(root, outputPath);
    const stat = await lstat(file);
    if (!stat.isFile() || await realpath(file) !== file || stat.size !== resource.bytes || stat.size > limit) {
      throw new Error('실제 빌드 파일 또는 크기가 다릅니다. ' + outputPath);
    }
    const bytes = await readFile(file);
    if (bytes.length !== stat.size || digest(bytes) !== sha256) throw new Error('빌드 해시 불일치 ' + outputPath);
    const objectId = 'sha256:' + sha256;
    if (!files.has(objectId)) total += bytes.length;
    if (total > limit * 4) throw new Error('로컬 그래프 총 크기 초과');
    files.set(objectId, bytes);
    resources.push({ id, kind, objectId, mediaType, ...(references.has(id) ? { references: references.get(id) } : {}) });
  }
  const features = join.features.map(({ id, entryChunkId }) => ({ id, entryChunkId }));
  const entries = new Set(features.map(f => f.entryChunkId));
  const manifest = {
    graphSchemaVersion: 1,
    applicationId: identity(host.applicationId),
    target: { platform: identity(host.platform), architecture: identity(host.architecture) },
    runtimeId: identity(host.runtimeId),
    snapshotId: 'local:' + join.build.captureId,
    features,
    chunks: join.chunks.map(chunk => ({
      id: chunk.id,
      kind: entries.has(chunk.id) ? 'entry' : chunk.kind,
      moduleFormat: chunk.moduleFormat,
      javascriptResourceId: chunk.javascriptResourceId,
      dependencies: chunk.dependencies.map(({ kind, specifier, chunkId }) => ({ kind, specifier, chunkId })),
      resourceIds: [...chunk.stylesheetResourceIds, ...chunk.assetResourceIds],
    })),
    resources,
    objects: Array.from(files, ([id, bytes]) => ({ id, sizeBytes: bytes.length })),
  };
  return { manifest, files, continuity: 'unknown' };
}

// 새 디렉터리만 사용하고 모든 객체를 기록한 뒤 마지막에 매니페스트를 만든다.
export async function writeLocalGraph(directory, graph) {
  const body = JSON.stringify(graph.manifest);
  if (Buffer.byteLength(body) > 4 * 1024 * 1024) throw new Error('로컬 매니페스트 크기 초과');
  const objects = graph.manifest.objects.map(({ id, sizeBytes }) => {
    const bytes = graph.files.get(id);
    if (!Buffer.isBuffer(bytes) || sizeBytes !== bytes.length || id !== 'sha256:' + digest(bytes)) {
      throw new Error('저장할 객체가 누락되거나 손상됐습니다.');
    }
    return [id.slice(7), Buffer.from(bytes)];
  });
  await mkdir(directory);
  await mkdir(path.join(directory, 'objects'));
  for (const [hex, bytes] of objects) {
    await writeFile(path.join(directory, 'objects', hex), bytes, { flag: 'wx' });
  }
  await writeFile(path.join(directory, 'manifest.json'), body, { flag: 'wx' });
}
