import {join} from 'node:path';
import {demand} from './common.mjs';

// 원본의 동적 요청과 번들러가 기록한 실제 청크 소속이 일치해야 한다.
// 패키지 안에서 이름이 같거나 같은 청크에 합쳐진 정적 모듈은 진입점이 아니다.
export function featureBindings(root,entries,dynamic,edges,owners) {
  const targets=new Set(),eager=new Set([join(root,'App.jsx')]);
  for (const list of dynamic.values()) for (const id of list) targets.add(id);
  for (const list of edges.values()) for (const id of list) eager.add(id);
  const seen=new Set();
  return entries.map(({id,entrySourceKey})=>{
    const file=join(root,entrySourceKey);
    const chunks=owners?.get(file);
    const details={file:entrySourceKey,feature:id};
    demand(targets.has(file) && !eager.has(file),'BUILD','기능은 프로젝트에서 동적으로만 가져오는 모듈이어야 합니다.',details);
    demand(chunks?.length===1 && chunks[0]!=='app.js' && !seen.has(chunks[0]),
      'BUILD','기능에 대응하는 독립 출력 청크 한 개를 확인할 수 없습니다.',details);
    seen.add(chunks[0]);
    return {id,entrySourceKey,entryChunkId:chunks[0]};
  });
}

// 형식 1은 기능 진입 청크를 entry로 분류한다. 원래 JS의 요청 종류는 바꾸지 않는다.
export function graphFeatures(chunks,entries=[]) {
  const features=[{id:'main',entryChunkId:'app.js'}];
  if (!entries.length) return features;
  const byId=new Map(chunks.map(c=>[c.id,c]));
  const ids=new Set(['main']),used=new Set(['app.js']);
  const reachable=new Set(['app.js']),eager=new Set();
  for (const key of reachable) {
    const chunk=byId.get(key);
    demand(chunk,'BUILD','기능의 청크가 없습니다.',{file:key});
    for (const edge of chunk.dependencies) {
      reachable.add(edge.chunkId);
      if (edge.kind!=='dynamic') eager.add(edge.chunkId);
    }
  }
  for (const {id,entrySourceKey,entryChunkId} of entries) {
    demand(!ids.has(id) && !used.has(entryChunkId) && reachable.has(entryChunkId) && !eager.has(entryChunkId),
      'BUILD','최종 JS에서 독립적인 기능의 동적 요청을 확인하세요.',{feature:id,file:entrySourceKey});
    ids.add(id);
    used.add(entryChunkId);
    byId.get(entryChunkId).kind='entry';
    features.push({id,entryChunkId});
  }
  return features;
}

// 여러 경로가 합류해도 같은 청크와 파일을 기능마다 한 번만 센다.
// 다른 기능의 진입점을 지나서 도달한 자원도 포함한다.
export function featureDependencies({features,chunks,resources}) {
  const code=new Map(chunks.map(c=>[c.id,c]));
  const files=new Map(resources.map(r=>[r.id,r]));
  return features.map(({id,entryChunkId})=>{
    const chunkIds=new Set([entryChunkId]),resourceIds=new Set();
    for (const key of chunkIds) {
      const chunk=code.get(key);
      resourceIds.add(chunk.javascriptResourceId);
      for (const target of chunk.resourceIds) resourceIds.add(target);
      for (const edge of chunk.dependencies) chunkIds.add(edge.chunkId);
    }
    for (const key of resourceIds) {
      const file=files.get(key);
      demand(file,'BUILD','기능이 요청한 파일이 없습니다.',{file:key,feature:id});
      for (const edge of file.references??[]) resourceIds.add(edge.resourceId);
    }
    return {id,entryChunkId,chunkIds:[...chunkIds].sort(),resourceIds:[...resourceIds].sort()};
  });
}

export function webFeatureDependencies(files,names,sheets,font,report,dependencies) {
  const chunks=Array.from(names,id=>({id,javascriptResourceId:id,dependencies:dependencies(id,files[id],names),resourceIds:[]}));
  const byId=new Map(chunks.map(c=>[c.id,c]));
  if (Object.hasOwn(files,'app.css')) byId.get('app.js').resourceIds.push('app.css');
  for (const group of report.deferredStyles??[]) {
    byId.get(group.chunkId).resourceIds.push(...group.imports.map(r=>r.resourceId));
  }
  const features=graphFeatures(chunks,report.featureEntries);
  const resources=Object.keys(files).map(id=>{
    const sheet=sheets?.get(id);
    const references=(sheet?.imports??[]).map(resourceId=>({resourceId}));
    for (const {name} of sheet?.pictures??[]) references.push({resourceId:name});
    if (font && id===(font.owner??'app.css')) references.push({resourceId:font.name});
    return {id,references};
  });
  return featureDependencies({features,chunks,resources});
}
