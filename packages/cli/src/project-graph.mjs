import {isAbsolute,join,relative,sep} from 'node:path';
import {Diagnostic,demand} from './common.mjs';

const compare=(a,b)=>a<b?-1:a>b?1:0;
const cssPrefix='spinon:sheet/';
const requestKind=type=>type==='ImportExpression'?'dynamic':type==='CallExpression'?'require':'static';
const rspackKind=new Map([
  ['esm import','static'],['esm export import','static'],['esm export import specifier','static'],
  ['import()','dynamic'],['cjs require','require'],
]);

// 변환 전의 위치는 원본 방문에서만 얻는다. 해석기가 중복 요청을 합쳐도 각 위치는 남긴다.
export function projectSources(root,nameFor) {
  const files=new Map(),owners=new Map();
  function source(file) {
    if(file==='.spinon-entry.jsx')return;
    const requests=new Map();
    files.set(join(root,file),{file,requests});
    return (specifier,parent,node,address)=>{
      const {line,column}=node.loc.start;
      let group=requests.get(specifier);
      if(!group)requests.set(specifier,group={sites:[],first:new Map(),kinds:new Map()});
      const kind=requestKind(parent.type);
      const site={file,line,column:column+1,kind};
      if(address){
        group.address=address.target;
        site.kind='url';
        site.specifier=address.specifier;
      }
      group.sites.push(site);
      if(!group.first.has(kind))group.first.set(kind,site);
    };
  }

  const groupAt=(id,specifier)=>files.get(id)?.requests.get(specifier);
  function resolve(id,specifier,kind,target) {
    const group=groupAt(id,specifier);
    if(!target || !group?.first.has(kind))return;
    if(group.target && group.target!==target){
      group.conflict=true;
      return;
    }
    group.target=target;
    group.kinds.set(kind,target);
  }

  // 실제 해석 결과를 그대로 반환하고 moduleParsed의 대상 집합과 대조한다.
  // 같은 종류의 요청이 여러 개여도 두 배열의 순서가 같다고 가정하지 않는다.
  const vite={
    name:'spinon-project-imports',enforce:'pre',
    async resolveId(specifier,importer,options){
      const group=groupAt(importer,specifier);
      if(!group)return;
      const kind=options.kind==='dynamic-import'?'dynamic':options.kind==='require-call'?'require':'static';
      const result=await this.resolve(specifier,importer,{...options,skipSelf:true});
      if(result && !result.external)resolve(importer,specifier,kind,result.id);
      else if(!result)group.missing=kind;
      return result;
    },
    moduleParsed(info){
      const file=files.get(info.id);
      if(!file)return;
      const eager=new Set(info.importedIds),lazy=new Set(info.dynamicallyImportedIds);
      for(const group of file.requests.values())for(const [kind,target] of group.kinds){
        if(!(kind==='dynamic'?lazy:eager).has(target))group.conflict=true;
      }
    },
    generateBundle(_,output){
      for(const chunk of Object.values(output)){
        if(chunk.type!=='chunk')continue;
        for(const id of chunk.moduleIds){
          if(!files.has(id))continue;
          if(!owners.has(id))owners.set(id,[]);
          owners.get(id).push(chunk.fileName);
        }
      }
    },
  };

  function rspackModules(modules,graph){
    const present=new Set();
    for(const m of modules){
      if(!files.has(m.resource))continue;
      present.add(m.resource);
      // 해석에 실패한 import()는 완성된 연결에 없고 비동기 블록에만 남을 수 있다.
      const blocks=[m];
      for(const block of blocks){
        blocks.push(...block.blocks);
        for(const dependency of block.dependencies){
          const {request,type}=dependency;
          const kind=rspackKind.get(type);
          const group=groupAt(m.resource,request);
          if(!kind || !group)continue;
          const target=graph.getModule(dependency);
          if(target)resolve(m.resource,request,kind,target.resource);
          else group.missing=kind;
        }
      }
    }
    // Rspack 로더의 resourcePath는 쿼리가 있는 모듈도 같은 경로로 보여 준다.
    // 최종 모듈에 없는 원본을 일반 JS로 보고하지 않는다.
    for(const id of files.keys())if(!present.has(id))files.delete(id);
  }

  function missing(file){
    const found=[];
    for(const item of files.values()){
      if(file && file!==item.file)continue;
      for(const group of item.requests.values()){
        if(!group.missing || group.kinds.has(group.missing))continue;
        const site=group.first.get(group.missing);
        if(site)found.push(site);
      }
    }
    if(found.length===1)return new Diagnostic('BUILD','가져올 모듈을 찾을 수 없습니다.',found[0]);
  }

  // 설치 경로는 내보내지 않는다. 외부 패키지는 알려진 번들러 이름까지만 표시한다.
  function describe(id,resources,png) {
    if(!id || /[?#]/.test(id))return null;
    if(id.startsWith(cssPrefix))id=join(root,id.slice(cssPrefix.length,-3));
    if(files.has(id))return {kind:'javascript',file:files.get(id).file};
    const file=relative(root,id).split(sep).join('/');
    if(isAbsolute(id) && !file.startsWith('../') && !file.split('/').includes('node_modules')){
      if(resources?.has(file))return {kind:'stylesheet',file,resourceId:resources.get(file)};
      if(/\.png$/i.test(file))return {kind:'image',file,resourceId:png?.idFor(id)??null};
      return {kind:'module',file};
    }
    const name=nameFor(id,root);
    return {kind:'dependency',file:/^(vendor|spinon)\//.test(name)?name:null};
  }

  function read(chunks=owners,resources,png,styles=[]){
    const modules=[],imports=[];
    for(const [id,{file,requests}] of files){
      const outputChunkIds=[...new Set(chunks.get(id))].sort();
      modules.push({file,outputChunkIds});
      for(const [specifier,group] of requests){
        demand(!group.conflict,'BUILD','같은 지정자의 해석 대상이 일치하지 않습니다.',group.sites[0]);
        for(const site of group.sites){
          const resolved=group.kinds.get(site.kind==='url'?'static':site.kind);
          if(site.kind==='url')demand(resolved===group.address,'BUILD','PNG 주소의 해석 대상이 다릅니다.',site);
          const target=describe(resolved,resources,png);
          const visible=!isAbsolute(specifier) && !/^[a-z][a-z\d+.-]*:|[?#\x00-\x1f\\]/i.test(specifier);
          imports.push({...site,specifier:visible?(site.specifier??specifier):null,target});
        }
      }
    }
    modules.sort((a,b)=>compare(a.file,b.file));
    imports.sort((a,b)=>compare(a.file,b.file)||a.line-b.line||a.column-b.column);
    styles.sort((a,b)=>compare(a.file,b.file));
    for(const group of styles)group.imports.sort((a,b)=>a.line-b.line||a.column-b.column);
    return {modules,imports,styles};
  }
  return {source,vite,rspackModules,missing,read};
}

// 빌드 후 실제 ESM을 다시 읽은 결과만 보고한다. 지도와 진단은 OTA 객체에 넣지 않는다.
export function projectGraph(input,chunks,resourceIds) {
  const output=chunks.map(({id,dependencies})=>({id,dependencies})).sort((a,b)=>compare(a.id,b.id));
  const emitted=new Set(output.map(c=>c.id));
  for(const {file,outputChunkIds} of input.modules){
    demand(outputChunkIds.every(id=>emitted.has(id)),'BUILD','소속 청크가 최종 출력에 없습니다.',{file});
  }
  const imports=input.imports.map(row=>{
    const id=row.target?.resourceId;
    if(!id || resourceIds.has(id))return row;
    return {...row,target:{...row.target,resourceId:null}};
  });
  const styles=input.styles.map(sheet=>{
    for(const {target,line,column} of sheet.imports){
      demand(resourceIds.has(target.resourceId),'BUILD','스타일이 참조한 자원이 최종 출력에 없습니다.',
        {file:sheet.file,line,column});
    }
    return resourceIds.has(sheet.resourceId)?sheet:{...sheet,resourceId:null};
  });
  return {modules:input.modules,imports,styles,chunks:output};
}
