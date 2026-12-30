import {lstatSync} from 'node:fs';
import {join,relative,sep} from 'node:path';
import {Diagnostic,demand} from './common.mjs';
import {classModules} from './css-classes.mjs';
import {graphStyle} from './graph-font.mjs';

const style=/\.css(?:[?#]|$)/i;
// NUL로 시작하면 Vite가 이 바인딩만 남은 지연 청크의 소스맵을 생략한다.
const prefix='spinon:sheet/';
const alias='spinon-entry.css';

// ESM에서 가져오기 순서와 클래스 바인딩을 유지하고 실제 스타일은 그래프에 연결한다.
export function scriptStyles(root,css,png) {
  const requests=new Map(),edges=new Map();
  const {modules,load:loadModule}=classModules(root);
  const load=name=>modules.get(name)?.js ?? 'export {};';
  let unknownStyle=false,captured,failure;
  const isProject=id=>id?.startsWith(root+sep) && !id.includes(sep+'node_modules'+sep);
  const viteId=name=>prefix+name+'.js';
  function request(file,value,parent,node) {
    if (!style.test(value)) return;
    const {line,column}=node.loc.start;
    const location={file,line,column:column+1};
    const local=value.endsWith('.module.css');
    demand(parent.type==='ImportDeclaration' && (local || !parent.specifiers.length),
      'BUILD','전역 CSS는 값 바인딩 없는 정적 import로 가져오세요.',location);
    const depth=file.split('/').length-1;
    const start=depth?'../'.repeat(depth):'./';
    const name=value.slice(start.length);
    demand(value.startsWith(start) && (local ? /^[a-z0-9_-]{1,60}\.module\.css$/.test(name) : name==='App.css' ||
      (/^[a-z0-9_-]{1,64}\.css$/.test(name) && name!=='app.css')),
      'BUILD','프로젝트 루트의 App.css 또는 소문자 CSS 파일을 직접 지정하세요.',location);
    const stat=lstatSync(join(root,name),{throwIfNoEntry:false});
    demand(stat?.isFile() && stat.size>0 && stat.size<=1048576,
      'BUILD','CSS 파일이 없거나 비어 있거나 1 MiB 이하의 일반 파일이 아닙니다.',location);
    if (local) {
      const {classes}=loadModule(name,location);
      for (const s of parent.specifiers) {
        if (s.type!=='ImportSpecifier' || s.importKind==='type') continue;
        const key=s.imported.name??s.imported.value;
        demand(key==='default' || Object.hasOwn(classes,key),'BUILD','스타일에 없는 클래스입니다.',
          {file,line:s.loc.start.line,column:s.loc.start.column+1});
      }
    }
    const id=join(root,file);
    if (!requests.has(id)) requests.set(id,new Map());
    const records=requests.get(id);
    if (!records.has(name)) records.set(name,{...location,specifier:value});
  }

  function viteResolve(id,importer) {
    demand(!id.startsWith(prefix),'BUILD','스타일의 내부 모듈 주소를 직접 가져올 수 없습니다.');
    if (!style.test(id)) return;
    const name=id.split('/').at(-1);
    demand(requests.get(importer)?.get(name)?.specifier===id,
      'BUILD','해석할 수 없는 CSS 참조입니다.');
    return viteId(name);
  }

  function viteModule({id,importedIds}) {
    if (!isProject(id)) return;
    edges.set(id,importedIds.map(child=>child.startsWith(prefix)?
      join(root,child.slice(prefix.length,-3)):child));
  }

  function rspackModules(modules,graph) {
    for (const m of modules) {
      if (style.test(m.resource)) {
        // 원본을 검사하지 않는 패키지에서 들어온 CSS도 빈 모듈로 사라지지 않게 한다.
        const owners=graph.getIncomingConnections(m);
        const name=relative(root,m.resource);
        if (!owners.length || owners.some(c=>!['esm import','esm import specifier','esm export import specifier'].includes(c.dependency?.type) ||
          requests.get(c.originModule?.resource)?.get(name)?.specifier!==c.dependency.request)) unknownStyle=true;
        continue;
      }
      if (!requests.size || !isProject(m.resource)) continue;
      const imports=graph.getOutgoingConnectionsInOrder(m)
        .filter(c=>c.dependency?.type==='esm import' || c.dependency?.type==='esm export import')
        .map(c=>c.module?.resource).filter(Boolean);
      edges.set(m.resource,imports);
    }
    capture();
  }

  // 독립 플러그인의 write 시점에는 원본 파일이 바뀌었을 수 있다.
  // 번들러가 모듈 순서를 확정했을 때 같은 빌드의 CSS와 글꼴도 고정한다.
  function capture() {
    try { captured=finish(); }
    catch (error) {
      if (!(error instanceof Diagnostic)) throw error;
      failure=error;
    }
  }
  function read() {
    if (failure) throw failure;
    demand(captured,'BUILD','번들러의 스타일 수집 결과가 없습니다.');
    return captured;
  }

  function finish() {
    demand(!unknownStyle,'BUILD','원본에서 확인할 수 없는 CSS 참조입니다.');
    if (!requests.size) return {result:graphStyle(root,css,undefined,png),webCss:css};
    // 변환이 끝난 시각과 모듈 목록의 열거 순서는 CSS 우선순위가 아니다.
    // 각 JS 모듈의 정적 연결을 첫 평가 순서로 방문한다. 지연 청크는 진입 경로에서 제외한다.
    const visited=new Set(),order=new Map(),reached=new Set();
    // 조합할 때 순환 검사를 마쳤다. 자식부터 첫 사용 위치에 한 번만 넣는다.
    function add(name,origin) {
      if (order.has(name)) return;
      for (const [child,at] of modules.get(name)?.dependencies??[]) add(child,at);
      order.set(name,origin);
    }
    const pending=[{id:join(root,'App.jsx')}];
    while (pending.length) {
      const {id,parent}=pending.pop();
      if (style.test(id)) {
        const name=relative(root,id),origin=requests.get(parent)?.get(name);
        demand(origin,'BUILD','번들러의 스타일 연결과 원본이 다릅니다.');
        reached.add(origin);
        add(name,origin);
        continue;
      }
      if (visited.has(id) || !edges.has(id)) continue;
      visited.add(id);
      const children=edges.get(id);
      for (let i=children.length-1;i>=0;i--) {
        if (isProject(children[i])) pending.push({id:children[i],parent:id});
      }
    }
    for (const [id,records] of requests) for (const [name,origin] of records) {
      if (reached.has(origin)) continue;
      // 지연 모듈도 번들러가 같은 파일을 해석했고 진입점에서 이미 적용한 경우만 공유한다.
      const shared=!visited.has(id) && order.has(name) && edges.get(id)?.includes(join(root,name));
      demand(shared,'BUILD','지연 모듈에서는 진입점에서 이미 가져온 CSS만 사용할 수 있습니다.',origin);
    }
    const names=[...order.keys()];
    const explicit=order.get('App.css');
    if (explicit) demand(css,'BUILD','App.css의 내용을 확인하세요.',explicit);
    const separate=explicit && names.at(-1)!=='App.css';
    if (separate) demand(!order.has(alias),'BUILD','App.css를 중간에 배치하면 '+alias+' 이름은 예약됩니다.',order.get(alias));
    const generated=new Map();
    if (separate) generated.set(alias,{file:'App.css',source:css});
    for (const sheet of modules.values()) {
      demand(!order.has(sheet.id),'BUILD','생성된 CSS Modules 자원과 이름이 겹칩니다.',order.get(sheet.id));
      generated.set(sheet.id,sheet);
    }
    const resources=names.map(name=>name==='App.css'?(separate?alias:'app.css'):modules.get(name)?.id??name);
    const styleImports=names.map((name,i)=>({...order.get(name),resourceId:resources[i],
      ...(modules.has(name) && {classes:modules.get(name).classes})}));
    const children=resources.filter(id=>id!=='app.css');
    const before=children.map(id=>'@import "./'+id+'";\n').join('');
    const webCss=before+(separate?'':css);
    try {
      const result=graphStyle(root,webCss,generated,png);
      return {result,styleImports,webCss};
    } catch(error) {
      // 생성한 가져오기 행을 원래 App.css의 행 번호에 포함하지 않는다.
      if (!separate && error instanceof Diagnostic && error.details.file==='App.css' && error.details.line) {
        if (error.details.line>children.length) error.details.line-=children.length;
        else if (error.details.line<=children.length) error.details=styleImports[error.details.line-1];
      }
      throw error;
    }
  }
  return {request,viteResolve,viteModule,rspackModules,capture,read,
    rspackLoad:id=>load(relative(root,id)),
    viteLoad:id=>id.startsWith(prefix)?load(id.slice(prefix.length,-3)):undefined};
}
