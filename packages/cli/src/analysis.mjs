import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { cssAnalysis } from './css-analysis.mjs';
import { embeddedAssets } from './embedded.mjs';
import { digest } from './graph-files.mjs';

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

export function saveAnalysis(out, bundle, bundleMs, writeMs) {
  const { report } = bundle;
  const types = { 'app.js': 'javascript', 'app.js.map': 'sourceMap', 'index.html': 'html', 'shell.html': 'html' };
  const files = report.files.map(f => ({ ...f, kind: types[f.name] }));
  const result = analysis({ ...report, files, bundleMs, writeMs });
  if (report.renderer === 'document') {
    result.embedded = embeddedAssets(bundle);
    if (bundle.css) result.css = cssAnalysis(bundle.css);
  }
  return persist(out, result);
}

// 실행 객체는 검증한 원본의 해시를 공유한다. 맵은 실제 저장한 UTF-8을 별도로 센다.
export function saveGraphAnalysis(out,report,graph,maps,bundleMs,writeMs) {
  const files = graph.manifest.resources.map(({id,kind,objectId})=>({
    name:id, kind, bytes:graph.files.get(objectId).length, sha256:objectId.slice(7),
  }));
  for (const [id,source] of maps) {
    files.push({name:'maps/'+id+'.map',kind:'sourceMap',bytes:Buffer.byteLength(source),sha256:digest(source)});
  }
  return persist(out,analysis({bundler:report.bundler,platform:report.platform,mode:'production',
    files,bundleMs,writeMs}));
}

export function saveWebAnalysis(out,report,outputs,css,bundleMs,writeMs) {
  const types={js:'javascript',map:'sourceMap',css:'stylesheet',ttf:'font',png:'image',html:'html'};
  const files=report.files.map(f=>({...f,kind:types[f.name.split('.').at(-1)]}));
  const result=analysis({...report,files,bundleMs,writeMs});
  const chunks=files.filter(f=>f.kind==='javascript').map(f=>[f.name,outputs[f.name]]);
  result.embedded=embeddedAssets({chunks,report,html:outputs['index.html'],css});
  return persist(out,result);
}

function persist(out,result) {
  writeFileSync(join(out, 'analysis.json'), JSON.stringify(result, null, 2) + '\n', { flag: 'wx' });
  return result;
}
