import { randomUUID } from 'node:crypto';
import { parse } from '@babel/parser';
import babel from '@babel/traverse';
import { compile } from './bundle.mjs';
import { saveGraphAnalysis } from './analysis.mjs';
import { Diagnostic, demand } from './common.mjs';
import { digest, writeLocalGraph } from './graph-files.mjs';

// 진입점과 모든 청크를 같은 디렉터리에 출력한다. 번들러가 남긴 지정자를 그대로 기록한다.
function dependencies(file, code, names) {
  let ast;
  try { ast = parse(code,{sourceType:'module',createImportExpressions:true}); }
  catch { throw new Diagnostic('BUILD','최종 파일을 ESM으로 읽을 수 없습니다.',{file}); }
  const edges = new Map();
  const reject = node => {
    throw new Diagnostic('BUILD','최종 JS의 모듈 참조나 실행 방식이 지원 범위를 벗어납니다.',
      {file,line:node.loc.start.line,column:node.loc.start.column+1});
  };
  function add({node}) {
    if (!node.source) return;
    const kind = node.type === 'ImportExpression' ? 'dynamic' : 'static';
    const specifier = node.source.value;
    if (node.phase || node.options || node.attributes?.length || node.source.type !== 'StringLiteral' ||
        !specifier.startsWith('./') || !names.has(specifier.slice(2))) reject(node);
    edges.set(kind+':'+specifier, {kind,specifier,chunkId:specifier.slice(2)});
  }
  babel.default(ast,{
    ImportDeclaration:add,ExportAllDeclaration:add,ExportNamedDeclaration:add,ImportExpression:add,
    AwaitExpression(path) { if (!path.getFunctionParent()) reject(path.node); },
    ForOfStatement(path) { if (path.node.await && !path.getFunctionParent()) reject(path.node); },
  });
  return Array.from(edges.values());
}

export function snapshot(files,platform,applicationId,runtimeId) {
  demand(['ios','android'].includes(platform),'BUILD','모바일 대상이 필요합니다.');
  const keys = Object.keys(files);
  const names = new Set(keys.filter(k=>/^[A-Za-z0-9_-]+\.js$/.test(k)).sort());
  demand(names.has('app.js') && names.size<=1024 && keys.length===names.size*2 &&
    Array.from(names).every(k=>typeof files[k]==='string' && typeof files[k+'.map']==='string'),
    'BUILD','진입점 app.js와 JS별 소스맵이 필요합니다. 별도 에셋은 아직 지원하지 않습니다.');
  const objects = new Map(), resources = [], chunks = [];
  let bytes = 0, imports = 0;
  for (const id of names) {
    let map;
    try { map = JSON.parse(files[id+'.map']); } catch {}
    demand(map?.version===3 && map.file===id && Array.isArray(map.sources) && typeof map.mappings==='string',
      'BUILD','JS 파일과 소스맵을 대조할 수 없습니다.',{file:id});
    const data = Buffer.from(files[id]);
    bytes += data.length;
    demand(data.length>0 && bytes<=64*1024*1024,'BUILD','빈 JS 또는 JS 합계 크기 초과입니다.');
    const objectId = 'sha256:'+digest(data);
    objects.set(objectId,data);
    resources.push({id,kind:'javascript',mediaType:'text/javascript',objectId});
    const refs = dependencies(id,files[id],names);
    imports += refs.length;
    demand(imports<=16384,'BUILD','모듈 참조 개수 한도를 넘었습니다.');
    chunks.push({id,kind:'dynamic',moduleFormat:'esm',javascriptResourceId:id,
      dependencies:refs,resourceIds:[]});
  }
  const byId = new Map(chunks.map(c=>[c.id,c]));
  const seen = new Set(['app.js']);
  for (const id of seen) {
    for (const {kind,chunkId} of byId.get(id).dependencies) {
      if (kind==='static') byId.get(chunkId).kind='static';
      seen.add(chunkId);
    }
  }
  demand(seen.size===names.size,'BUILD','진입점에 연결되지 않은 JS 파일이 있습니다.');
  byId.get('app.js').kind='entry';
  const manifest = {
    graphSchemaVersion:1,applicationId,target:{platform,architecture:platform==='ios' ? 'arm64' : 'arm64-v8a'},
    runtimeId,snapshotId:'local:'+randomUUID(),features:[{id:'main',entryChunkId:'app.js'}],
    chunks,resources,objects:Array.from(objects,([id,data])=>({id,sizeBytes:data.length})),
  };
  demand(Buffer.byteLength(JSON.stringify(manifest))<=4*1024*1024,'BUILD','로컬 그래프의 크기 한도를 넘었습니다.');
  return {manifest,files:objects};
}

export async function buildGraph(directory,out,platform,bundler,applicationId,runtimeId) {
  const start = performance.now();
  const {files,...report} = await compile(directory,platform,'production',bundler,true);
  const graph = snapshot(files,platform,applicationId,runtimeId);
  const {graphSchemaVersion,snapshotId,target,chunks} = graph.manifest;
  const maps = chunks.map(({id})=>[id,files[id+'.map']]);
  const built = performance.now();
  try {
    await writeLocalGraph(out,graph,maps);
    saveGraphAnalysis(out,report,graph,maps,built-start,performance.now()-built);
  } catch (error) {
    if (error instanceof TypeError) throw new Diagnostic('BUILD',error.message);
    throw new Diagnostic('PROJECT','그래프와 분석 자료를 저장하지 못했습니다. 새 출력 경로와 쓰기 권한을 확인하세요.');
  }
  return {...report,analysis:'analysis.json',graphSchemaVersion,snapshotId,target,applicationId,runtimeId,entry:'main',
    chunks:chunks.length,objects:graph.files.size};
}
