import {lstatSync} from 'node:fs';
import {join,relative,sep} from 'node:path';
import {relativeStyle,styleFile,styleId,validModule,validStyle} from './style-assets.mjs';
import {Diagnostic,demand,projectInfo} from './common.mjs';
import {featureBindings} from './feature-entries.mjs';
import {classModules} from './css-classes.mjs';
import {graphStyle} from './graph-font.mjs';
import {styleOrder,bindStyles} from './style-order.mjs';

const style=/\.css(?:[?#]|$)/i;
// NUL로 시작하면 Vite가 이 바인딩만 남은 지연 청크의 소스맵을 생략한다.
const prefix='spinon:sheet/';
const alias='spinon-entry.css';

// ESM에서 가져오기 순서와 클래스 바인딩을 유지하고 실제 스타일은 그래프에 연결한다.
export function scriptStyles(root,css,png,web=false) {
  const requests=new Map(),resolved=new Map(),edges=new Map(),dynamic=new Map();
  const features=lstatSync(join(root,'spinon.json'),{throwIfNoEntry:false}) ? projectInfo(root).featureEntries : undefined;
  const {modules,load:loadModule}=classModules(root);
  const load=name=>modules.get(name)?.js ?? 'export {};';
  let unknownStyle=false,captured,failure,viteOwners;
  const isProject=id=>id?.startsWith(root+sep) && !id.includes(sep+'node_modules'+sep);
  const viteId=name=>prefix+name+'.js';
  function request(file,value,parent,node) {
    if (!style.test(value)) return;
    const {line,column}=node.loc.start;
    const location={file,line,column:column+1};
    const local=value.endsWith('.module.css');
    demand(parent.type==='ImportDeclaration' && (local || !parent.specifiers.length),
      'BUILD','전역 CSS는 값 바인딩 없는 정적 import로 가져오세요.',location);
    const name=relativeStyle(file,value);
    demand((value.startsWith('./') || value.startsWith('../')) &&
      (local ? validModule(name) : name==='App.css' || (validStyle(name) && name!=='app.css')),
      'BUILD','프로젝트 안의 App.css 또는 소문자 CSS 파일을 직접 지정하세요.',location);
    let stat;
    try { stat=lstatSync(styleFile(root,name)); }
    catch { throw new Diagnostic('BUILD','CSS 파일의 경로와 실제 이름을 확인하세요.',location); }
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
    if (!resolved.has(id)) resolved.set(id,new Map());
    resolved.get(id).set(value,name);
    const records=requests.get(id);
    if (!records.has(name)) records.set(name,{...location,specifier:value});
  }

  function viteResolve(id,importer) {
    demand(!id.startsWith(prefix),'BUILD','스타일의 내부 모듈 주소를 직접 가져올 수 없습니다.');
    if (!style.test(id)) return;
    const name=resolved.get(importer)?.get(id);
    demand(name,
      'BUILD','해석할 수 없는 CSS 참조입니다.');
    return viteId(name);
  }

  function viteModule({id,importedIds,dynamicallyImportedIds}) {
    if (!isProject(id)) return;
    if (dynamicallyImportedIds?.length) dynamic.set(id,dynamicallyImportedIds);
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
          resolved.get(c.originModule?.resource)?.get(c.dependency.request)!==name)) unknownStyle=true;
        continue;
      }
      if ((!requests.size && !features) || !isProject(m.resource)) continue;
      const connections=graph.getOutgoingConnectionsInOrder(m);
      dynamic.set(m.resource,connections.filter(c=>c.dependency?.type==='import()')
        .map(c=>c.module?.resource).filter(Boolean));
      const imports=connections
        .filter(c=>c.dependency?.type==='esm import' || c.dependency?.type==='esm export import')
        .map(c=>c.module?.resource).filter(Boolean);
      edges.set(m.resource,imports);
    }
    capture();
  }

  // 독립 플러그인의 write 시점에는 원본 파일이 바뀌었을 수 있다.
  // 번들러가 모듈 순서를 확정했을 때 같은 빌드의 CSS와 글꼴도 고정한다.
  function capture(options,output) {
    if (output) {
      // 독립 플러그인 호출자가 write 직전에 바꿀 수 있는 출력 객체를 다시 읽지 않는다.
      viteOwners=new Map();
      for (const chunk of Object.values(output)) {
        if (chunk.type!=='chunk' || !chunk.facadeModuleId) continue;
        if (!viteOwners.has(chunk.facadeModuleId)) viteOwners.set(chunk.facadeModuleId,[]);
        viteOwners.get(chunk.facadeModuleId).push(chunk.fileName);
      }
    }
    try { captured=finish(); }
    catch (error) {
      if (!(error instanceof Diagnostic)) throw error;
      failure=error;
    }
  }
  function read(owners=viteOwners) {
    if (failure) throw failure;
    demand(captured,'BUILD','번들러의 스타일 수집 결과가 없습니다.');
    return {...captured,
      ...(features && {featureEntries:featureBindings(root,features,dynamic,edges,owners)}),
      ...(captured.groups?.size && {deferredStyles:bindStyles(captured.groups,owners)})};
  }

  function finish() {
    demand(!unknownStyle,'BUILD','원본에서 확인할 수 없는 CSS 참조입니다.');
    const trace={styles:[],skip:0};
    if (!requests.size) return {result:graphStyle(root,css,undefined,png,web,trace),webCss:css,styleRequests:trace.styles};
    const {initial:order,deferred,groups}=styleOrder({root,requests,edges,dynamic,modules,isProject});
    const names=[...order.keys()];
    const explicit=order.get('App.css');
    if (explicit) demand(css,'BUILD','App.css의 내용을 확인하세요.',explicit);
    const separate=explicit && names.at(-1)!=='App.css';
    if (separate) demand(!order.has(alias) && !deferred.has(alias),'BUILD','App.css를 중간에 배치하면 '+alias+' 이름은 예약됩니다.',order.get(alias));
    const generated=new Map();
    if (separate) generated.set(alias,{file:'App.css',source:css});
    const resource=name=>name==='App.css'?(separate?alias:'app.css'):styleId(name,web);
    // JS가 연결한 경로를 합성 지시문에서만 원본으로 되돌린다. 자식의 주소는
    // 실제 선언한 파일을 기준으로 읽고, 출력 이름 충돌은 파일을 쓰기 전에 거부한다.
    const owners=new Set();
    for (const [file,at] of [...order,...deferred]) {
      const id=resource(file);
      demand(!owners.has(id),'BUILD','생성된 스타일 자원과 이름이 겹칩니다.',at);
      owners.add(id);
      if (file!=='App.css' && id!==file) generated.set(id,modules.get(file)??{file});
    }
    const record=([name,origin])=>({...origin,resourceId:resource(name),
      ...(modules.has(name) && {classes:modules.get(name).classes})});
    const resources=names.map(resource);
    const styleImports=Array.from(order,record);
    for (const [id,items] of groups) groups.set(id,Array.from(items,record));
    const later=Array.from(deferred,record);
    const children=resources.filter(id=>id!=='app.css');
    const links=items=>items.map(id=>'@import "./'+id+'";\n').join('');
    const webCss=links(children)+(separate?'':css);
    // 전체 파일 수와 바이트는 함께 검사하고 지연된 연결은 첫 화면에서 제외한다.
    const pending=links(later.map(item=>item.resourceId));
    try {
      trace.skip=pending.length+webCss.length-(separate?0:css.length);
      const result=graphStyle(root,pending+webCss,generated,png,web,trace);
      if (pending) {
        const sheet=result.sheets.get('app.css');
        sheet.imports.splice(0,later.length);
        result.css=sheet.source=sheet.source.slice(pending.length);
        if (sheet.webSource) sheet.webSource=webCss;
      }
      const styleIds=new Map([...order.keys(),...deferred.keys()].map(name=>[name,resource(name)]));
      return {result,styleImports,webCss,groups,styleIds,styleRequests:trace.styles};
    } catch(error) {
      // 생성한 가져오기 행을 원래 App.css의 행 번호에 포함하지 않는다.
      if (!separate && error instanceof Diagnostic) {
        const {importer}=error.details;
        const at=importer??error.details;
        if (at.file==='App.css' && at.line) {
          const count=later.length+children.length;
          if (at.line>count) at.line-=count;
          else {
            const origin=[...later,...styleImports][at.line-1];
            if (importer) error.details.importer=origin;
            else error.details=origin;
          }
        }
      }
      throw error;
    }
  }
  return {request,viteResolve,viteModule,rspackModules,capture,read,
    rspackLoad:id=>load(relative(root,id)),
    viteLoad:id=>id.startsWith(prefix)?load(id.slice(prefix.length,-3)):undefined};
}
