import { tanStackModule } from './router-memory.mjs';
import { runtime, shared } from './refresh.mjs';
import MagicString from 'magic-string';
import { rspack } from '@rspack/core';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { demand, Diagnostic, host, documentHost, virtualList, localWebView } from './common.mjs';

const require = createRequire(import.meta.url);
const loader = fileURLToPath(new URL('./rspack-source.cjs',import.meta.url));
const componentLoader = require.resolve('./rspack-component.cjs');
const name = 'SpinonSingleBundle';

// 순환 참조에서 Rspack이 모듈 없는 진입 파일을 만들 수 있다.
// 내부 임시 이름이 실제 지정자로 바뀐 뒤에만 이 파일 자체의 지도를 만든다.
function entryMap(compilation,files) {
  if(Object.hasOwn(files,'app.js.map'))return;
  const code=files['app.js'];
  const match=/^import "\.\/([\w-]+\.js)";\n\n$/.exec(code);
  if(!match || match[0]!==code)return;
  const target=match[1];
  if(!files[target] || !files[target+'.map'])return;
  const chunks=[...compilation.chunks],graph=compilation.chunkGraph;
  const entry=chunks.find(c=>c.name==='app');
  if(!entry?.canBeInitial() || entry.hasRuntime() || entry.files.size!==1 || !entry.files.has('app.js'))return;
  if([...graph.getChunkModulesIterable(entry)].length || [...graph.getChunkEntryModulesIterable(entry)].length)return;
  if(!chunks.some(c=>c.canBeInitial() && c.hasRuntime() && c.files.has(target)))return;
  files['app.js.map']=new MagicString(code).generateMap({
    file:'app.js',source:'spinon/rspack-entry.js',hires:true,includeContent:true,
  }).toString();
}

export class SpinonRspackPlugin {
  constructor(entry,source,boundary,component) {
    this.component = component;
    this.entry = entry;
    this.source = source;
    this.boundary = boundary;
  }
  apply(compiler) {
    const virtual = new rspack.experiments.VirtualModulesPlugin({[this.entry]:this.source});
    virtual.apply(compiler);
    if (this.component) compiler.hooks.normalModuleFactory.tap(name,factory=>{
      // Rspack은 모듈 선언을 식별자 순서로 출력한다. Vue 런타임과 로더의 설치 위치가
      // 순서를 바꾸지 않게 로더 해석이 끝난 뒤 식별자에만 고정된 패키지 이름을 쓴다.
      if (this.component.framework==='vue') {
        factory.hooks.afterResolve.tap(name,({createData})=>{
          if (createData && createData.request===componentLoader+'!'+createData.resource) {
            createData.request='@spinon/cli/rspack-component.cjs!'+createData.resource;
          }
        });
      }
      // 컴파일러가 쓰는 패키지만 고정한다. 앱의 다른 의존성은 앱 폴더에서 찾는다.
      factory.hooks.beforeResolve.tap(name,request=>{
        if (/^(?:vue|@vue\/runtime-(?:core|dom)|@spinon\/(?:vue|svelte|router|platform)|svelte)(?:\/|$)/.test(request.request)) {
          request.context=dirname(import.meta.filename);
        }
      });
    });
    compiler.hooks.thisCompilation.tap(name,compilation=>{
      rspack.NormalModule.getCompilationHooks(compilation).loader.tap(name,context=>{
        if (this.png) context.spinonPng = this.png.load;
        if (this.boundary.styles) context.spinonStyle = this.boundary.styles.rspackLoad;
        context.spinonInspect = this.boundary.plugin.transform;
        if (this.component) context.spinonComponent = this.component.transform;
      });
      if (this.boundary.styles) compilation.hooks.finishModules.tap(name,modules=>{
        this.boundary.sources?.rspackModules(modules,compilation.moduleGraph);
        this.boundary.styles.rspackModules(modules,compilation.moduleGraph);
      });
      compilation.hooks.processAssets.tap({
        name,stage:rspack.Compilation.PROCESS_ASSETS_STAGE_REPORT,
      },assets=>{
        this.result = compilation;
        this.files = Object.fromEntries(Object.entries(assets).map(([file,asset])=>[file,asset.source().toString()]));
        if(this.boundary.sources)entryMap(compilation,this.files);
        this.resources = Array.from(compilation.modules,m=>m.resource).filter(Boolean);
        if (this.boundary.styles) {
          this.owners=new Map();
          for (const m of compilation.modules) {
            if (!m.resource || !m.resource.startsWith(compiler.context+'/') || m.resource.includes('/node_modules/')) continue;
            const chunks=Array.from(compilation.chunkGraph.getModuleChunksIterable(m));
            this.owners.set(m.resource,chunks.flatMap(c=>Array.from(c.files)).filter(id=>id.endsWith('.js')));
          }
        }
      });
    });
    // 유효성 검사를 마친 뒤 CLI만 새 출력 경로에 파일을 쓴다.
    compiler.hooks.shouldEmit.tap(name,()=>false);
  }
}

export function rspackConfiguration({directory,mode,source,boundary,nameFor,graph=false,renderer,part,component,png}) {
  const entry = join(directory,'.spinon-entry.jsx');
  const plugin = new SpinonRspackPlugin(entry,source.replaceAll('spinon:', 'spinon-'),boundary,component);
  plugin.png=png;
  const alias = {'spinon-app':join(directory,'App.jsx'),'spinon-host':renderer === 'document' ? documentHost : join(host,'../button-host.mjs')};
  const plugins = [plugin];
  if (component) {
    alias['spinon-app'] = join(directory,'App.'+component.framework);
    alias['vue$'] = component.mobile ? '@vue/runtime-core' : '@vue/runtime-dom';
    plugins.push(new rspack.DefinePlugin({__VUE_OPTIONS_API__:true,
      __VUE_PROD_DEVTOOLS__:false,__VUE_PROD_HYDRATION_MISMATCH_DETAILS__:false}));
  }
  if (renderer === 'document') alias['@spinon/react/local-web-view$'] = localWebView;
  if (renderer === 'document') alias['@spinon/react/virtual-list$'] = virtualList;
  alias['@spinon/platform/native$'] = require.resolve('@spinon/platform/native');
  alias['@spinon/platform$'] = require.resolve('@spinon/platform');
  alias['@spinon/platform/png$'] = require.resolve('@spinon/platform/png');
  alias['spinon-touch$'] = require.resolve('./web-touch.mjs');
  alias['@spinon/platform/touch$'] = require.resolve('@spinon/platform/touch');
  alias['@spinon/router$'] = require.resolve('@spinon/router');
  for (const pkg of ['react','react-dom','react-reconciler','scheduler']) alias[pkg] = dirname(require.resolve(pkg));
  if (part?.host) alias['spinon-refresh$'] = runtime;
  if (part?.key) {
    delete alias.react;
    for (const [id,path] of part.aliases) alias[id.replace('spinon:', 'spinon-')+'$'] = path;
    for (const [id,path] of Object.entries(shared)) alias[id+'$'] = path;
  }
  const swc = parser=>({
    loader:'builtin:swc-loader',
    options:{swcrc:false,configFile:false,sourceMaps:true,jsc:{
      parser,target:'es2022',transform:{react:{runtime:'automatic',development:false}},
    }},
  });
  const config = {
    context:directory, entry:graph ? {app:entry} : entry, mode, target:['web','es2022'], cache:false,devtool:'hidden-source-map',
    plugins,infrastructureLogging:{level:'error'},
    resolve:{alias,extensions:['.js','.jsx','.ts','.tsx','.mjs','.json']},
    module:{rules:[
      // 교체 대상은 ESM으로 검증됐다. 상위 package.json 유무로 .js의 모듈 종류와 정렬이 바뀌지 않게 한다.
      ...(part?.key ? [{test:path=>path.endsWith('.js') && part.sources.has(path),type:'javascript/esm'}] : []),
      ...(!component ? [{test:tanStackModule,enforce:'pre',loader}] : []),
      ...(component?.framework==='vue' && component.mobile ? [
        {test:/\/vue-router\/dist\/devtools-[\w-]+\.mjs$/,enforce:'pre',loader},
      ] : []),
      ...(component ? [{test:component.framework==='vue' ? /\.vue$/ : /\.svelte$/,
        type:'javascript/auto',loader:componentLoader}] : []),
      ...(boundary.styles ? [{test:/\.css$/i,type:'javascript/auto',
        loader:fileURLToPath(new URL('./rspack-stylesheet.cjs',import.meta.url))}] : []),
      ...(png ? [{test:/\.png$/i,type:'javascript/auto',loader:fileURLToPath(new URL('./rspack-png.cjs',import.meta.url))}]
        : renderer === 'document' ? [{test:/\.png$/i,type:'asset/inline'}] : []),
      {test:/\.[cm]?[jt]sx?$/,exclude:/node_modules/,enforce:'pre',loader},
      {test:/\.[cm]?jsx?$/,exclude:/node_modules/,use:[swc({syntax:'ecmascript',jsx:true})]},
      {test:/\.[cm]?tsx?$/,exclude:/node_modules/,use:[swc({syntax:'typescript',tsx:true})]},
    ]},
    optimization:{moduleIds:'natural',chunkIds:'natural',minimize:false,concatenateModules:false,
      runtimeChunk:false,splitChunks:false},
    output:{filename:'app.js',pathinfo:false,globalObject:'globalThis',iife:true,
      ...(graph ? {iife:false,filename:'[name].js',chunkFilename:'chunk-[id].js',library:{type:'modern-module'}} : {}),
      devtoolModuleFilenameTemplate:info=>nameFor(resolve(directory,info.absoluteResourcePath),directory)},
  };
  function read(stats) {
    demand(plugin.result === stats?.compilation && plugin.result && plugin.files,
      'BUILD','같은 Rspack 설정으로 컴파일한 결과가 필요합니다.');
    if (boundary.failure) throw boundary.failure;
    if (stats.hasErrors() || stats.hasWarnings()) {
      const report=stats.toJson({all:false,errors:true,warnings:true});
      const first=report.errors?.[0] || report.warnings?.[0];
      const original = first?.moduleName;
      const file=original?.startsWith('./') ? original.slice(2) : null;
      const missing=file && boundary.sources?.missing(file);
      if (missing) throw missing;
      const position = first?.code==='ModuleBuildError' && boundary.syntax.get(file);
      throw new Diagnostic('BUILD','Rspack의 소스와 import 경로를 확인하세요.',{
        file,line:position?.line ?? null,column:position?.column ?? null,
        reason:position ? '원본 모듈의 구문이 올바르지 않습니다.' : graph ? 'ESM 청크를 생성할 수 없습니다.' : '모듈을 단일 실행 파일로 변환할 수 없습니다.',
      });
    }
    const files=plugin.files;
    if (graph) return {files,moduleIds:plugin.resources,owners:plugin.owners};
    demand(files && Object.keys(files).length===2 && files['app.js'] && files['app.js.map'],
      'BUILD','Rspack은 단일 JS 번들과 소스맵만 허용합니다.');
    return {code:files['app.js'],map:files['app.js.map'],moduleIds:plugin.resources};
  }
  return {config,read};
}

export async function rspackBuild(input) {
  const {config,read}=rspackConfiguration(input);
  const compiler=rspack(config);
  let stats;
  try {
    stats = await new Promise((resolve,reject)=>compiler.run((e,s)=>e ? reject(e) : resolve(s)));
  } finally {
    await new Promise((resolve,reject)=>compiler.close(e=>e ? reject(e) : resolve()));
  }
  return read(stats);
}
