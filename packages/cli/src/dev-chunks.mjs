import {projectGraph} from './project-graph.mjs';
import {featureDependencies} from './feature-entries.mjs';
import { compile } from './bundle.mjs';
import { digest } from './graph-files.mjs';
import { embeddedSource,snapshot,webChunks } from './graph.mjs';

// 개발 서버에서 실제 프로덕션 청크를 다시 빌드한다. 무작위 스냅샷 ID는 변경 판단에 넣지 않는다.
export async function developmentChunks(directory,platform,bundler,storageId,webButtonTaps='same-button') {
  const start=performance.now();
  const result=await compile(directory,platform,'production',bundler,true,'document',undefined,webButtonTaps);
  const {files,shell,images,css,font,sheets,diagnostics,execution}=result;
  const report={renderer:'document',platform,bundler:result.bundler,diagnostics,execution,
    ...(result.featureEntries && {featureEntries:result.featureEntries}),
    ...(result.styleSources && {styleSources:result.styleSources}),
    ...(result.styleImports && {styleImports:result.styleImports}),
    ...(result.deferredStyles && {deferredStyles:result.deferredStyles}),
    files:Object.keys(files).sort().map(name=>({name,bytes:Buffer.byteLength(files[name]),sha256:digest(files[name])}))};
  let bundle;
  if (platform==='web') {
    const web=await webChunks(result,storageId);
    report.files=web.files;
    report.projectGraph=web.projectGraph;
    if (web.featureDependencies) report.featureDependencies=web.featureDependencies;
    bundle={html:files['index.html'],files,modules:report.files.filter(f=>f.name.endsWith('.js')).map(f=>f.name)};
  } else {
    const runtimeId=result.featureEntries?'preview:0.1.0:feature-styles':'preview:0.1.0:chunk-styles';
    const graph=snapshot(files,platform,'dev.spinon.preview',runtimeId,images,css,font,sheets,result.deferredStyles,result.featureEntries);
    if (result.featureEntries) report.featureDependencies=featureDependencies(graph.manifest);
    report.projectGraph=projectGraph(result.projectSources,graph.manifest.chunks,new Set(graph.manifest.resources.map(r=>r.id)));
    const {payload,target}=embeddedSource(graph);
    for (const {id,kind,objectId} of graph.manifest.resources) {
      if (kind!=='javascript') report.files.push({name:id,bytes:graph.files.get(objectId).length,sha256:objectId.slice(7)});
    }
    bundle={shell,code:payload,target,files,modules:graph.manifest.chunks.map(chunk=>chunk.id)};
  }
  report.files.sort((a,b)=>Number(b.name==='app.js')-Number(a.name==='app.js'));
  report.buildMs=Math.round(performance.now()-start);
  report.finishedAt=new Date().toISOString();
  return {...bundle,report,chunks:true};
}

// 이전 페이지의 지연 요청은 최신 파일을 받을 수 없다. 검증된 출력 목록 이외의 경로도 열지 않는다.
export function serveChunk(req,send,bundle,generation) {
  const path='/chunks/'+generation+'/';
  const name=req.url.slice(path.length);
  if (!req.url.startsWith(path) || !Object.hasOwn(bundle.files,name) || name==='index.html') {
    return send('',undefined,404);
  }
  const body=bundle.files[name];
  if (name.endsWith('.js')) return send(body+'\n//# sourceMappingURL='+name+'.map','text/javascript');
  if (name.endsWith('.map')) return send(body,'application/json');
  if (name.endsWith('.css')) return send(body,'text/css');
  if (name.endsWith('.png')) return send(body,'image/png');
  if (name.endsWith('.ttf')) return send(body,'font/ttf');
  return send('',undefined,404);
}

export function chunkPage(bundle,generation,client) {
  const prefix='/chunks/'+generation+'/';
  const tag='<script type="module" src="./app.js"></script>';
  const start=bundle.html.lastIndexOf(tag);
  const head=bundle.html.slice(0,start);
  return (bundle.files['app.css'] ? head.replace('href="./app.css"','href="'+prefix+'app.css"') : head)
    +client+bundle.html.slice(start).replace('./app.js',prefix+'app.js');
}
