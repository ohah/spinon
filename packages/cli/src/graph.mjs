import { mkdir,writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { randomUUID } from 'node:crypto';
import { parse } from '@babel/parser';
import babel from '@babel/traverse';
import { prefix } from './graph-png.mjs';
import { projectGraph } from './project-graph.mjs';
import { featureDependencies,graphFeatures,webFeatureDependencies } from './feature-entries.mjs';
import { validAsset,validStyle } from './style-assets.mjs';
import { compile } from './bundle.mjs';
import { installDeferredStyles } from './deferred-styles.mjs';
import { saveGraphAnalysis,saveWebAnalysis } from './analysis.mjs';
import { Diagnostic, demand } from './common.mjs';
import { digest, writeLocalGraph } from './graph-files.mjs';

// 진입점과 모든 청크를 같은 디렉터리에 출력한다. 번들러가 남긴 지정자를 그대로 기록한다.
function dependencies(file, code, names, images, assets, capture) {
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
    capture?.request(kind,specifier.slice(2),node.start);
    edges.set(kind+':'+specifier, {kind,specifier,chunkId:specifier.slice(2)});
  }
  babel.default(ast,{
    ...(capture && {Identifier({node}) { capture.identifiers.add(node.name); }}),
    ImportDeclaration:add,ExportAllDeclaration:add,ExportNamedDeclaration:add,ImportExpression:add,
    StringLiteral({node}) {
      if (!images || !node.value.startsWith(prefix)) return;
      if (!images.has(node.value)) reject(node);
      assets.add(node.value);
    },
    AwaitExpression(path) { if (!path.getFunctionParent()) reject(path.node); },
    ForOfStatement(path) { if (path.node.await && !path.getFunctionParent()) reject(path.node); },
  });
  return Array.from(edges.values());
}

// 지연 요청과 대상은 번들러의 원본 모듈 정보와 최종 ESM 양쪽에서 확인한다.
function attachStyles(chunks,sheets,groups) {
  const lazy=new Set(),eager=new Set(['app.js']);
  const byId=new Map();
  for (const chunk of chunks) {
    byId.set(chunk.id,chunk);
    for (const edge of chunk.dependencies) (edge.kind==='dynamic'?lazy:eager).add(edge.chunkId);
  }
  const linked=new Set();
  const roots=new Set(['app.css']);
  for (const {chunkId,imports} of groups) {
    const ids=imports.map(s=>s.resourceId);
    demand(lazy.has(chunkId) && !eager.has(chunkId) && !linked.has(chunkId) && ids.length &&
      new Set(ids).size===ids.length && ids.every(id=>id!=='app.css' && sheets.has(id)),
      'BUILD','지연 스타일의 청크 또는 자원이 잘못됐습니다.',imports[0]);
    linked.add(chunkId);
    byId.get(chunkId).resourceIds.unshift(...ids);
    for (const id of ids) roots.add(id);
  }
  for (const sheet of sheets.values()) for (const id of sheet.imports) {
    demand(!roots.has(id),'BUILD','직접 연결한 스타일과 자식 참조가 겹칩니다.');
    roots.add(id);
  }
  demand(roots.size===sheets.size,'BUILD','소유 청크가 없는 스타일이 있습니다.');
}

export function snapshot(files,platform,applicationId,runtimeId,images,css,font,sheets,deferredStyles=[],featureEntries) {
  demand(['ios','android'].includes(platform),'BUILD','모바일 대상이 필요합니다.');
  const keys = Object.keys(files);
  const names = new Set(keys.filter(k=>/^[A-Za-z0-9_-]+\.js$/.test(k)).sort());
  demand(names.has('app.js') && names.size<=1024 && keys.length===names.size*2 &&
    Array.from(names).every(k=>typeof files[k]==='string' && typeof files[k+'.map']==='string'),
    'BUILD','진입점 app.js와 JS별 소스맵이 필요합니다. 그래프 밖의 파일은 허용하지 않습니다.');
  const objects = new Map(), resources = [], chunks = [];
  const used=new Set();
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
    const assets=new Set();
    const refs = dependencies(id,files[id],names,images,assets);
    for (const url of assets) used.add(url);
    imports += refs.length;
    demand(imports<=16384,'BUILD','모듈 참조 개수 한도를 넘었습니다.');
    chunks.push({id,kind:'dynamic',moduleFormat:'esm',javascriptResourceId:id,
      dependencies:refs,resourceIds:Array.from(assets).sort()});
  }
  for (const {pictures=[]} of sheets?.values()??[]) for (const {id,bytes} of pictures) {
    demand(images?.get(id)?.equals(bytes),'BUILD','스타일과 PNG 원본이 다릅니다.');
    used.add(id);
  }
  for (const id of Array.from(used).sort()) {
    const data=images.get(id);
    const objectId='sha256:'+digest(data);
    objects.set(objectId,data);
    resources.push({id,kind:'image',mediaType:'image/png',objectId});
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
  const entry=byId.get('app.js');
  entry.kind='entry';
  if (font) {
    const owned=deferredStyles.length && font.owner!=='app.css' && sheets?.has(font.owner);
    demand((css || owned) && font.bytes.length<=1048576,'BUILD','글꼴의 스타일 또는 크기를 확인하세요.');
    const objectId='sha256:'+digest(font.bytes);
    objects.set(objectId,font.bytes);
    resources.push({id:font.id,kind:'font',mediaType:'font/ttf',objectId});
  }
  demand(!deferredStyles.length || sheets,'BUILD','지연 스타일의 파일이 없습니다.');
  if (sheets) {
    attachStyles(chunks,sheets,deferredStyles);
    demand((!font || sheets.has(font.owner)) && sheets.get('app.css')?.source===css,'BUILD','가져온 스타일의 진입점을 확인하세요.');
    for (const [id,{source,imports,pictures=[]}] of sheets) {
      if (id==='app.css' && !css && deferredStyles.length) continue;
      const data=Buffer.from(source);
      const objectId='sha256:'+digest(data);
      objects.set(objectId,data);
      const references=imports.map(resourceId=>({kind:'stylesheet-import',resourceId}));
      for (const picture of pictures) references.push({kind:'asset-url',resourceId:picture.id});
      if (font?.owner===id) references.push({kind:'asset-url',resourceId:font.id});
      resources.push({id,kind:'stylesheet',mediaType:'text/css',objectId,...(references.length?{references}:{})});
    }
    if (css || !deferredStyles.length) entry.resourceIds.unshift('app.css');
  } else if (css!==undefined && css!=='') {
    demand(typeof css==='string' && css.isWellFormed() && Buffer.byteLength(css)<=1048576 &&
      !/<\/style|\0/i.test(css),'BUILD','내장 그래프의 스타일 크기 또는 내용이 잘못됐습니다.');
    const data=Buffer.from(css);
    const objectId='sha256:'+digest(data);
    objects.set(objectId,data);
    resources.push({id:'app.css',kind:'stylesheet',mediaType:'text/css',objectId,
      ...(font ? {references:[{kind:'asset-url',resourceId:font.id}]} : {})});
    entry.resourceIds.unshift('app.css');
  }
  const manifest = {
    graphSchemaVersion:1,applicationId,target:{platform,architecture:platform==='ios' ? 'arm64' : 'arm64-v8a'},
    runtimeId,snapshotId:'local:'+randomUUID(),features:graphFeatures(chunks,featureEntries),
    chunks,resources,objects:Array.from(objects,([id,data])=>({id,sizeBytes:data.length})),
  };
  demand(Buffer.byteLength(JSON.stringify(manifest))<=4*1024*1024,'BUILD','로컬 그래프의 크기 한도를 넘었습니다.');
  return {manifest,files:objects};
}

// 내장용 JSON은 네이티브 컴파일러에 문자열을 전달하는 컨테이너다. 그래프 본문은 그대로 둔다.
export function embeddedSource(graph) {
  const manifest = JSON.stringify(graph.manifest);
  const target = JSON.stringify([graph.manifest.applicationId,graph.manifest.runtimeId,digest(manifest)]);
  const binary=new Set(graph.manifest.resources.filter(r=>r.kind==='image'||r.kind==='font').map(r=>r.objectId));
  demand(graph.files.size<=1024,'BUILD','내장 그래프 객체 한도를 넘었습니다.');
  const objects = Array.from(graph.files,([id,bytes])=>{
    demand('sha256:'+digest(bytes)===id,'BUILD','내장 객체의 해시가 다릅니다.');
    if (binary.has(id)) return [id.slice(7),[bytes.toString('base64')]];
    const source = bytes.toString('utf8');
    demand(Buffer.from(source).equals(bytes),'BUILD','내장 텍스트 파일이 올바르지 않습니다.');
    return [id.slice(7),source];
  });
  const payload = JSON.stringify([manifest,objects]);
  demand(Buffer.byteLength(payload)<=8388608,'BUILD','내장 그래프는 직렬화한 결과가 8 MiB 이하여야 합니다.');
  return {target,payload};
}

export async function buildGraph(directory,out,platform,bundler,applicationId,runtimeId,embedded) {
  const start = performance.now();
  const result=await compile(directory,platform,'production',bundler,true,embedded ? 'document' : undefined);
  return writeGraph(result,out,applicationId,runtimeId,embedded,start);
}

export async function writeGraph(result,out,applicationId,runtimeId,embedded,start) {
  const {files,shell,images,css,font,sheets,projectSources,...report}=result;
  const {platform}=report;
  const graph = snapshot(files,platform,applicationId,runtimeId,images,css,font,sheets,report.deferredStyles,report.featureEntries);
  if (report.featureEntries) report.featureDependencies=featureDependencies(graph.manifest);
  const {graphSchemaVersion,snapshotId,target,chunks} = graph.manifest;
  if (projectSources) report.projectGraph=projectGraph(projectSources,chunks,new Set(graph.manifest.resources.map(r=>r.id)));
  const maps = chunks.map(({id})=>[id,files[id+'.map']]);
  const packaged = embedded && embeddedSource(graph);
  const built = performance.now();
  try {
    await writeLocalGraph(out,graph,maps);
    saveGraphAnalysis(out,report,graph,maps,built-start,performance.now()-built);
  } catch (error) {
    if (error instanceof TypeError) throw new Diagnostic('BUILD',error.message);
    throw new Diagnostic('PROJECT','그래프와 분석 자료를 저장하지 못했습니다. 새 출력 경로와 쓰기 권한을 확인하세요.');
  }
  let native;
  if (packaged) {
    const {nativeBuild} = await import('./native.mjs');
    native = nativeBuild(platform,packaged.payload,out,false,shell,false,embedded.origin,packaged.target,embedded.storageId,embedded.linkScheme,embedded.external,embedded.ota,embedded.platformEvents,embedded.nativeModule,embedded.platformActions);
  }
  return {...report,...(native && {native,renderer:'document',embedded:true}),analysis:'analysis.json',graphSchemaVersion,snapshotId,target,applicationId,runtimeId,entry:'main',
    chunks:chunks.length,objects:graph.files.size};
}

export async function buildWebChunks(directory,out,bundler,storageId,webButtonTaps='same-button') {
  const start=performance.now();
  const result=await compile(directory,'web','production',bundler,true,'document',undefined,webButtonTaps);
  return writeWebChunks(result,out,storageId,start);
}

export async function webChunks(result,storageId) {
  const {files,shell,css,font,sheets,projectSources,...report}=result;
  const keys=Object.keys(files).sort();
  const names=new Set(keys.filter(k=>/^[A-Za-z0-9_-]+\.js$/.test(k)));
  demand(names.has('app.js') && keys.length===names.size*2 &&
    Array.from(names).every(k=>typeof files[k]==='string' && typeof files[k+'.map']==='string'),
    'BUILD','웹 ESM 파일과 소스맵 쌍이 필요합니다.');
  const readChunks=()=>Array.from(names,id=>({id,dependencies:dependencies(id,files[id],names)}));
  let chunks=report.deferredStyles?undefined:readChunks();
  files['index.html']=shell.replace('</body></html>','<script type="module" src="./app.js"></script></body></html>');
  if (font || sheets) {
    if (sheets) {
      for (const [name,{source,webSource,pictures=[]}] of sheets) {
        if (name==='app.css' && !css && report.deferredStyles) continue;
        for (const picture of pictures) {
          demand(validAsset(picture.name) && picture.name.endsWith('.png'),'BUILD','웹 그림 경로가 잘못됐습니다.');
          if (Object.hasOwn(files,picture.name)) {
            demand(picture.bytes.equals(files[picture.name]),'BUILD','웹 PNG의 내용이 다릅니다.');
            continue;
          }
          files[picture.name]=picture.bytes;
          keys.push(picture.name);
        }
        demand(validStyle(name),'BUILD','웹 스타일 파일 이름이 잘못됐습니다.');
        files[name]=webSource??source;
        keys.push(name);
      }
    } else {
      files['app.css']=css;
      keys.push('app.css');
    }
    if (font) {
      demand(validAsset(font.name) && font.name.endsWith('.ttf'),'BUILD','웹 글꼴 경로가 잘못됐습니다.');
      files[font.name]=font.bytes;
      keys.push(font.name);
    }
    if (css) files['index.html']=files['index.html'].replace('<style>'+css+'</style>','<link rel="stylesheet" href="./app.css">');
  }
  if (report.deferredStyles) {
    keys.push(...installDeferredStyles(files,names,report.deferredStyles,dependencies));
  }
  if (projectSources || report.featureEntries) chunks??=readChunks();
  if (projectSources) report.projectGraph=projectGraph(projectSources,chunks,new Set(Object.keys(files)));
  if (report.featureEntries) report.featureDependencies=webFeatureDependencies(files,chunks,sheets,font,report);
  if (storageId) files['index.html']=(await import('./settings.mjs')).settingsPage(files['index.html'],storageId);
  const metadata={...report,analysis:'analysis.json',renderer:'document',schemaVersion:1,mode:'production',chunks:names.size,
    files:[...keys,'index.html'].map(name=>({name,bytes:Buffer.byteLength(files[name]),sha256:digest(files[name])}))};
  return metadata;
}

export async function writeWebChunks(result,out,storageId,start) {
  const metadata=await webChunks(result,storageId);
  const {files,shell,font,sheets}=result;
  const built=performance.now();
  try {
    await mkdir(out);
    const folders=new Set();
    for (const [name,body] of Object.entries(files)) {
      // 새 출력 폴더 아래에서 이 빌드가 직접 만든 폴더만 공유한다.
      let parent=out;
      for (const part of name.split('/').slice(0,-1)) {
        parent=join(parent,part);
        if (!folders.has(parent)) {
          await mkdir(parent);
          folders.add(parent);
        }
      }
      await writeFile(join(out,name),body,{flag:'wx'});
    }
    await writeFile(join(out,'report.json'),JSON.stringify(metadata,null,2)+'\n',{flag:'wx'});
    const inline=font || sheets ? undefined : shell.match(/<style>(.*?)<\/style>/s)?.[1];
    saveWebAnalysis(out,metadata,files,inline,built-start,performance.now()-built);
  } catch (error) {
    if (error instanceof TypeError) throw new Diagnostic('BUILD',error.message);
    throw new Diagnostic('PROJECT','새 웹 출력 폴더와 쓰기 권한을 확인하세요.');
  }
  return metadata;
}
