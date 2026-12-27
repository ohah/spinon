// 하나의 C02 개발 도구 실행에서 얻은 원본을 로컬에 쓰고 CLI와 같은 형식으로 크기를 기록한다.
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { analysis } from '../../packages/cli/src/analysis.mjs';
import { writeLocalGraph } from './local-graph.mjs';
import { captureViteResourceGraphJoin } from './vite-resource-graph-join.mjs';
import { captureRspackResourceGraphJoin } from './rspack-resource-graph-join.mjs';

const [bundler, platform, directory] = process.argv.slice(2);
if (!['vite', 'rspack'].includes(bundler) || !['android', 'ios'].includes(platform) || !directory) {
  throw new Error('번들러, 모바일 플랫폼, 새 출력 경로가 필요합니다.');
}
const capture = bundler === 'vite' ? captureViteResourceGraphJoin : captureRspackResourceGraphJoin;
const localTarget = {
  applicationId: 'net.example.app', runtimeId: 'runtime:fixture', platform,
  architecture: platform === 'android' ? 'arm64-v8a' : 'arm64',
};
const start = performance.now();
const { joinedSnapshot, localGraph } = await capture({ localTarget });
const built = performance.now();
await writeLocalGraph(directory, localGraph);
const written = performance.now();
const files = joinedSnapshot.resources.map(({ outputPath: name, kind, bytes, sha256 }) => ({ name, kind, bytes, sha256 }));
const report = analysis({ bundler, platform, mode: 'production', files, bundleMs: built - start, writeMs: written - built });
await writeFile(join(directory, 'analysis.json'), JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
console.log(JSON.stringify(report));
