import {join,relative} from 'node:path';
import {demand} from './common.mjs';

// 모듈 처리 완료 시각과 관계없이, 정적 연결을 각 진입점의 평가 순서로 방문한다.
// 지연 JS는 첫 화면에 없는 파일만 별도로 보유한다.
export function styleOrder({root,requests,edges,dynamic,modules,isProject,web}) {
  const initial=new Map(),deferred=new Map(),reached=new Set(),targets=new Set();
  const entry=join(root,'App.jsx');
  function walk(start,order) {
    const visited=new Set(),pending=[{id:start}];
    function add(name,origin) {
      if (initial.has(name) || order.has(name)) return;
      demand(name!=='App.css' || order===initial,'BUILD','App.css는 진입점에서 가져오세요.',origin);
      for (const [child,at] of modules.get(name)?.dependencies??[]) add(child,at);
      order.set(name,origin);
    }
    while (pending.length) {
      const {id,parent}=pending.pop();
      if (/\.css$/i.test(id)) {
        const name=relative(root,id),origin=requests.get(parent)?.get(name);
        demand(origin,'BUILD','번들러의 스타일 연결과 원본이 다릅니다.');
        reached.add(origin);
        add(name,origin);
        continue;
      }
      if (visited.has(id) || !edges.has(id)) continue;
      visited.add(id);
      for (const target of dynamic.get(id)??[]) if (isProject(target)) targets.add(target);
      const children=edges.get(id);
      for (let i=children.length-1;i>=0;i--) {
        if (isProject(children[i])) pending.push({id:children[i],parent:id});
      }
    }
    return visited;
  }
  const eager=walk(entry,initial);
  const groups=new Map();
  // 순회 중 발견된 중첩 import()도 검사한다. 같은 지연 진입점은 한 번만 방문한다.
  if (web) for (const id of targets) {
    if (eager.has(id)) continue;
    const order=new Map();
    walk(id,order);
    if (!order.size) continue;
    groups.set(id,order);
    for (const [key,at] of order) if (!deferred.has(key)) deferred.set(key,at);
  }
  for (const [id,records] of requests) for (const [name,origin] of records) {
    if (reached.has(origin)) continue;
    const shared=!eager.has(id) && initial.has(name) && edges.get(id)?.includes(join(root,name));
    demand(shared,'BUILD',web?'지연 스타일을 지원하는 웹 청크 또는 진입점에서 연결된 CSS가 필요합니다.':
      '지연 모듈에서는 진입점에서 이미 가져온 CSS만 사용할 수 있습니다.',origin);
  }
  return {initial,deferred,groups};
}

// 최종 파일을 알 수 없거나 서로 다른 순서가 한 청크로 합쳐졌다면 미리 적용하지 않는다.
export function bindStyles(groups,owners) {
  const output=new Map();
  for (const [id,imports] of groups) {
    const chunks=owners?.get(id);
    demand(chunks?.length===1 && chunks[0]!=='app.js','BUILD',
      '스타일을 적용할 지연 청크 한 개를 확인할 수 없습니다.',imports[0]);
    const chunkId=chunks[0];
    const previous=output.get(chunkId);
    if (previous) {
      demand(previous.length===imports.length && previous.every((s,i)=>s.resourceId===imports[i].resourceId),
        'BUILD','같은 청크의 지연 스타일 순서가 다릅니다.',imports[0]);
    } else output.set(chunkId,imports);
  }
  return Array.from(output,([chunkId,imports])=>({chunkId,imports})).sort((a,b)=>a.chunkId<b.chunkId?-1:1);
}
