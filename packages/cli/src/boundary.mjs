import { pngAddresses } from './png-address.mjs';
import { isBuiltin } from 'node:module';
import { adaptRouter } from './router-memory.mjs';
import { isAbsolute, relative, sep } from 'node:path';
import { parse } from '@babel/parser';
import babel from '@babel/traverse';
import { isElementCall, markElements } from './source-locations.mjs';
import { Diagnostic } from './common.mjs';

const browser = new Set(['window','open','location','history','frames','parent','top','opener',
  'XMLHttpRequest','requestIdleCallback','cancelIdleCallback',
  'Worker','SharedWorker','WorkerGlobalScope','importScripts','ServiceWorker','ServiceWorkerContainer',
  'OffscreenCanvas','HTMLCanvasElement','CanvasRenderingContext2D','ImageBitmap','createImageBitmap',
  'WebGLRenderingContext','WebGL2RenderingContext','GPU','GPUDevice','GPUCanvasContext']);
const browserNavigator = new Set(['serviceWorker','gpu','geolocation','mediaDevices','clipboard','share','canShare']);
const node = new Set(['process','fs','Buffer','setImmediate','clearImmediate','__filename','__dirname']);
const member = path=>path?.isMemberExpression() || path?.isOptionalMemberExpression();
const property = path=>{
  const prop = path?.node.property;
  if (!prop) return;
  if (!path.node.computed && prop.type==='Identifier') return prop.name;
  if (prop.type==='StringLiteral') return prop.value;
};
const literal = n=>n?.type==='StringLiteral' ? n.value :
  n?.type==='TemplateLiteral' && !n.expressions.length ? n.quasis[0].value.cooked : null;

function findReferences(code,file,mobile,syntax,graph,elements,styles,request,addresses) {
  const plugins = [];
  if (/\.[cm]?tsx?$/.test(file)) plugins.push('typescript');
  if (/\.[jt]sx$/.test(file)) plugins.push('jsx');
  let tree;
  try { tree = parse(code,{sourceType:'unambiguous',plugins,createImportExpressions:true}); }
  catch (error) {
    // 번들러에서도 이 파일의 변환이 실패할 때만 원본 구문 위치를 사용한다.
    if (error.loc) syntax.set(file,{line:error.loc.line,column:error.loc.column+1});
    return [];
  }
  const found = [];
  const record = (path,api,kind)=>{
    const {line,column} = path.node.loc.start;
    const location = file.length <= 240 && !/[\x00-\x1f]/.test(file) ? file : null;
    if (kind === 'node-module') {
      throw new Diagnostic('BUILD','브라우저와 모바일에서는 Node 내장 모듈을 가져올 수 없습니다.',
        {kind,api,file:location,line,column:column+1});
    }
    if (found.length < 64) found.push({kind,api,file:location,line,column:column+1});
  };
  function specifier(path) {
    const value = literal(path.node);
    if (graph && (value===null || path.parent.options || path.parent.attributes?.length || path.parent.phase)) {
      const {line,column} = path.node.loc.start;
      throw new Diagnostic('BUILD','로컬 그래프는 고정된 모듈 이름과 속성 없는 import만 받습니다.',
        {file,line,column:column+1});
    }
    if (value) request?.(value,path.parent,path.node);
    if (value) styles?.request(file,value,path.parent,path.node);
    if (value && isBuiltin(value)) record(path,value,'node-module');
  }
  function declaration(path) {
    const n = path.node;
    if (!n.source || n.importKind==='type' || n.exportKind==='type') return;
    if (n.specifiers?.length && n.specifiers.every(s=>s.importKind==='type' || s.exportKind==='type')) return;
    specifier(path.get('source'));
  }
  function inspect(path,name) {
    const parent = path.parentPath;
    if (parent.isUnaryExpression({operator:'typeof'})) return;
    const access = member(parent) && path.key==='object' ? property(parent) : null;
    if (name==='process' && access==='env' && !parent.node.computed &&
        member(parent.parentPath) && !parent.parentPath.node.computed && property(parent.parentPath)==='NODE_ENV') return;
    if (node.has(name)) return record(path,name,'node-global');
    if (!mobile) return;
    if (browser.has(name)) return record(path,name,'browser-global');
    if (name==='navigator' && browserNavigator.has(access)) {
      // navigator 자체가 없어도 안전한 전역 존재 검사만 제외한다.
      if (parent.node.optional && member(path) && parent.parentPath.isUnaryExpression({operator:'typeof'})) return;
      record(path,'navigator.'+access,'browser-global');
    }
    if (name==='document' && access==='createElement' && parent.parentPath.isCallExpression() &&
        literal(parent.parentPath.node.arguments[0])?.toLowerCase()==='canvas')
      record(path,'canvas','browser-global');
    if (name==='document' && ['location','defaultView'].includes(access))
      record(path,'document.'+access,'browser-global');
  }
  babel.default(tree,{
    ImportDeclaration:declaration,ExportNamedDeclaration:declaration,ExportAllDeclaration:declaration,
    NewExpression(path) { addresses?.visit(path); },
    ImportExpression(path) { specifier(path.get('source')); },
    CallExpression(path) {
      if (elements && isElementCall(path)) elements.push(path.node);
      if (path.get('callee').isIdentifier({name:'require'}) && !path.scope.getBinding('require') && path.node.arguments.length)
        specifier(path.get('arguments.0'));
    },
    JSXOpeningElement(path) {
      if (path.isJSXOpeningElement() && path.node.name.type === 'JSXIdentifier') elements?.push(path.node);
      if (mobile && path.get('name').isJSXIdentifier({name:'canvas'})) record(path.get('name'),'canvas','browser-global');
    },
    ReferencedIdentifier(path) {
      const name = path.node.name;
      if (!path.isIdentifier() || path.scope.getBinding(name) || path.findParent(p=>p.isTSType())) return;
      if (name==='globalThis' && path.key==='object' && member(path.parentPath)) {
        const prop = property(path.parentPath);
        if (prop) inspect(path.parentPath,prop);
      } else {
        inspect(path,name);
      }
    },
  });
  return found;
}

// 실행 여부를 알 수 없는 전역 접근은 경고한다. 내장 모듈 해석 실패는 빌드 오류로 돌려준다.
export function hostBoundary(root,platform,graph=false,locations,framework,styles,sources) {
  const diagnostics = [];
  const syntax = new Map();
  let failure;
  return {
    syntax,styles,sources,
    inspectScript(source,file,start,end) {
      // 단일 파일 컴포넌트의 태그를 제외하면서 원본의 줄과 UTF-16 열을 보존한다.
      const code = source.slice(0,start).replace(/[^\n\r]/g,' ')+source.slice(start,end);
      try {
        diagnostics.push(...findReferences(code,file,platform!=='web',syntax,false,null));
      } catch (error) {
        if (!(error instanceof Diagnostic)) throw error;
        failure = error;
        // Vite가 덧붙이는 플러그인 오류 코드가 원래 진단을 덮지 않도록 분리한다.
        throw new Error(error.message);
      }
    },
    plugin:{
      name:'spinon-host-boundary',enforce:'pre',
      transform(code,id) {
        if (!isAbsolute(id) || !/\.[cm]?[jt]sx?$/.test(id)) return;
        if (platform!=='web') {
          const router=adaptRouter(code,id,framework);
          if (router) return router;
        }
        const file = relative(root,id).split(sep).join('/');
        if (/^\.\.\//.test(file) || file.split('/').includes('node_modules')) return;
        const elements = locations && /\.[jt]sx?$/.test(file) ? [] : null;
        try {
          const request=sources?.source(file);
          const addresses=request && pngAddresses(root,file,code,request);
          diagnostics.push(...findReferences(code,file,platform!=='web',syntax,graph,elements,styles,request,addresses));
          if (elements) return markElements(code, id, file, elements, locations);
          return addresses?.result(id);
        }
        catch (error) {
          if (!(error instanceof Diagnostic)) throw error;
          // 번들러가 throw된 객체의 code를 PLUGIN_ERROR로 바꾸므로 원본과 분리한다.
          failure = error;
          throw new Error(error.message);
        }
      },
    },
    get failure() { return failure; },
    result() {
      diagnostics.sort((a,b)=>a.file<b.file ? -1 : a.file>b.file ? 1 : a.line-b.line || a.column-b.column);
      return {execution:platform==='web' ? 'browser' : 'spinon-js-runtime',diagnostics:diagnostics.slice(0,64)};
    },
  };
}
