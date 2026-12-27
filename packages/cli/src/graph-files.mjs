import { createHash } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';

export const digest = bytes => createHash('sha256').update(bytes).digest('hex');

// 새 디렉터리만 사용하고 모든 객체를 기록한 뒤 마지막에 매니페스트를 만든다.
export async function writeLocalGraph(directory, graph, maps = []) {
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
  if (maps.length) {
    await mkdir(path.join(directory, 'maps'));
    for (const [id, source] of maps) {
      if (!/^[A-Za-z0-9_-]+\.js$/.test(id)) throw new Error('소스맵 파일 이름 오류');
      await writeFile(path.join(directory, 'maps', id+'.map'), source, {flag:'wx'});
    }
  }
  await writeFile(path.join(directory, 'manifest.json'), body, { flag: 'wx' });
}
