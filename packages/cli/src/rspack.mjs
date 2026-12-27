import { runtime, shared } from './refresh.mjs';
import { rspack } from '@rspack/core';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { demand, Diagnostic, host, documentHost, virtualList } from './common.mjs';

const require = createRequire(import.meta.url);
const loader = fileURLToPath(new URL('./rspack-source.cjs',import.meta.url));
const name = 'SpinonSingleBundle';

export class SpinonRspackPlugin {
  constructor(entry,source,boundary) {
    this.entry = entry;
    this.source = source;
    this.boundary = boundary;
  }
  apply(compiler) {
    const virtual = new rspack.experiments.VirtualModulesPlugin({[this.entry]:this.source});
    virtual.apply(compiler);
    compiler.hooks.thisCompilation.tap(name,compilation=>{
      rspack.NormalModule.getCompilationHooks(compilation).loader.tap(name,context=>{
        context.spinonInspect = this.boundary.plugin.transform;
      });
      compilation.hooks.processAssets.tap({
        name,stage:rspack.Compilation.PROCESS_ASSETS_STAGE_REPORT,
      },assets=>{
        this.files = Object.fromEntries(Object.entries(assets).map(([file,asset])=>[file,asset.source().toString()]));
        this.resources = Array.from(compilation.modules,m=>m.resource).filter(Boolean);
      });
    });
    // 유효성 검사를 마친 뒤 CLI만 새 출력 경로에 파일을 쓴다.
    compiler.hooks.shouldEmit.tap(name,()=>false);
  }
}

export async function rspackBuild({directory,mode,source,boundary,nameFor,graph=false,renderer,part}) {
  const entry = join(directory,'.spinon-entry.jsx');
  const plugin = new SpinonRspackPlugin(entry,source.replaceAll('spinon:', 'spinon-'),boundary);
  const alias = {'spinon-app':join(directory,'App.jsx'),'spinon-host':renderer === 'document' ? documentHost : join(host,'../button-host.mjs')};
  if (renderer === 'document') alias['@spinon/react/virtual-list$'] = virtualList;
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
  const compiler = rspack({
    context:directory, entry:graph ? {app:entry} : entry, mode, target:['web','es2022'], cache:false,devtool:'hidden-source-map',
    plugins:[plugin],infrastructureLogging:{level:'error'},
    resolve:{alias,extensions:['.js','.jsx','.ts','.tsx','.mjs','.json']},
    module:{rules:[
      ...(renderer === 'document' ? [{test:/\.png$/i,type:'asset/inline'}] : []),
      {test:/\.[cm]?[jt]sx?$/,exclude:/node_modules/,enforce:'pre',loader},
      {test:/\.[cm]?jsx?$/,exclude:/node_modules/,use:[swc({syntax:'ecmascript',jsx:true})]},
      {test:/\.[cm]?tsx?$/,exclude:/node_modules/,use:[swc({syntax:'typescript',tsx:true})]},
    ]},
    optimization:{moduleIds:'natural',chunkIds:'natural',minimize:false,concatenateModules:false,
      runtimeChunk:false,splitChunks:false},
    output:{filename:'app.js',pathinfo:false,globalObject:'globalThis',iife:true,
      ...(graph ? {iife:false,filename:'[name].js',chunkFilename:'chunk-[id].js',library:{type:'modern-module'}} : {}),
      devtoolModuleFilenameTemplate:info=>nameFor(resolve(directory,info.absoluteResourcePath),directory)},
  });
  let stats;
  try {
    stats = await new Promise((resolve,reject)=>compiler.run((e,s)=>e ? reject(e) : resolve(s)));
  } finally {
    await new Promise((resolve,reject)=>compiler.close(e=>e ? reject(e) : resolve()));
  }
  if (boundary.failure) throw boundary.failure;
  if (stats.hasErrors() || stats.hasWarnings()) {
    const report=stats.toJson({all:false,errors:true,warnings:true});
    const first=report.errors?.[0] || report.warnings?.[0];
    const original = first?.moduleName;
    const file=original?.startsWith('./') ? original.slice(2) : null;
    const position = first?.code==='ModuleBuildError' && boundary.syntax.get(file);
    throw new Diagnostic('BUILD','Rspack의 소스와 import 경로를 확인하세요.',{
      file,line:position?.line ?? null,column:position?.column ?? null,
      reason:position ? '원본 모듈의 구문이 올바르지 않습니다.' : graph ? 'ESM 청크를 생성할 수 없습니다.' : '모듈을 단일 실행 파일로 변환할 수 없습니다.',
    });
  }
  const files=plugin.files;
  if (graph) return {files,moduleIds:plugin.resources.sort()};
  demand(files && Object.keys(files).length===2 && files['app.js'] && files['app.js.map'],
    'BUILD','Rspack은 단일 JS 번들과 소스맵만 허용합니다.');
  return {code:files['app.js'],map:files['app.js.map'],moduleIds:plugin.resources.sort()};
}
