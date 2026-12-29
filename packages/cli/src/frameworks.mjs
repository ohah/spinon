import { createHash } from 'node:crypto';
import { join, relative, isAbsolute } from 'node:path';
import { build } from 'vite';
import { appShell, moduleNames, nameFor, touchEntry } from './bundle.mjs';
import { hostBoundary } from './boundary.mjs';
import { demand, Diagnostic, projectRoot } from './common.mjs';

function bootstrap(framework, mobile) {
  const app = "import App from 'spinon:app';\n";
  if (mobile) return app + "import {createAppRoot} from '@spinon/"+framework+"';createAppRoot().mount(App);";
  return app + (framework === 'vue'
    ? "import {createApp} from 'vue';createApp(App).mount('#app');"
    : "import {mount} from 'svelte';mount(App,{target:document.getElementById('app')});");
}

async function component(source,filename,framework,mobile,dev,boundary) {
  if (framework==='svelte') {
    const {compile,parse} = await import('svelte/compiler');
    const tree = parse(source,{modern:true,filename});
    for (const part of [tree.module,tree.instance]) {
      if (part) boundary.inspectScript(source,filename,part.content.start,part.content.end);
    }
    const {js,css} = compile(source,{filename,generate:'client',dev,
      experimental:mobile ? {customRenderer:'@spinon/svelte/renderer'} : {}});
    if (css?.code) throw Error('스타일은 App.css에 작성하세요.');
    return {code:js.code,map:js.map};
  }
  const {parse,compileScript} = await import('@vue/compiler-sfc');
  const {descriptor,errors} = parse(source,{filename});
  if (errors.length) throw errors[0];
  if (!descriptor.template || !descriptor.scriptSetup || descriptor.styles.length || descriptor.script ||
      descriptor.customBlocks.length || [descriptor.template,descriptor.scriptSetup].some(part=>part.lang || part.src)) {
    throw Error('template과 JavaScript script setup을 사용하고 스타일은 App.css에 작성하세요.');
  }
  const range = descriptor.scriptSetup.loc;
  boundary.inspectScript(source,filename,range.start.offset,range.end.offset);
  const result = compileScript(descriptor,{id:'spinon',isProd:!dev,inlineTemplate:true,
    templateOptions:{compilerOptions:{hoistStatic:false}}});
  return {code:result.content,map:result.map};
}

function localName(name) {
  return name && name.length<=240 && !/[\\:\p{C}]/u.test(name) &&
    !name.split('/').some(p=>!p || p==='.' || p==='..') ? name : null;
}

// 생성한 진입점과 컴파일러가 참조하는 런타임은 CLI에서 고정한 한 인스턴스로 통일한다.
export async function compileFramework(directory,platform,mode,framework,bundler='vite',webButtonTaps) {
  demand(['vite','rspack'].includes(bundler),'USAGE','번들러를 확인하세요.');
  demand(['vue','svelte'].includes(framework),'USAGE','프레임워크 이름을 확인하세요.');
  const mobile = platform !== 'web';
  directory=projectRoot(directory);
  const {shell,css} = appShell(directory);
  const boundary = hostBoundary(directory,platform,false,undefined,framework);
  const entry = join(directory,'.spinon-entry.mjs');
  const file = 'App.'+framework;
  const start = performance.now();
  const js = (!mobile && webButtonTaps==='same-button' ? "import 'spinon:touch';\n" : '') +
    bootstrap(framework,mobile);
  let chunk;
  let problem;
  const plugin = {
    name:'spinon-'+framework,
    enforce:'pre',
    resolveId(id) {
      if (id===entry) return '\0spinon:entry.mjs';
      if (id==='spinon:touch') return touchEntry;
      if (id==='spinon:app') return join(directory,file);
      if (id==='vue') id=mobile ? '@vue/runtime-core' : '@vue/runtime-dom';
      if (/^(@spinon\/(vue|svelte|router|platform)|@vue\/runtime-(core|dom)|svelte)(\/|$)/.test(id)) {
        return this.resolve(id,import.meta.filename,{skipSelf:true});
      }
    },
    load(id) { if (id==='\0spinon:entry.mjs') return js; },
    async transform(source,id) {
      if (!id.endsWith('.'+framework)) return;
      const name=relative(directory,id);
      try {
        const result=await component(source,name,framework,mobile,mode==='development',boundary);
        // Svelte는 원본 맵에 파일명만 기록한다. Rspack은 프로젝트 기준 경로를 받는다.
        if (bundler==='rspack' && framework==='svelte' && name.includes('/') && result.map?.sources?.length===1) {
          result.map.sources[0]=name;
        }
        return result;
      } catch (error) {
        const location=boundary.syntax.get(name) ?? error.loc?.start ??
          (error.start && {line:error.start.line,column:error.start.column+1});
        problem = {file:localName(name),line:location?.line ?? null,column:location?.column ?? null,
          reason:String(error.message).replaceAll(directory+'/','').split('\n')[0].slice(0,180)};
        throw error;
      }
    },
  };
  try {
    if (bundler==='rspack') {
      const {rspackBuild} = await import('./rspack.mjs');
      chunk = await rspackBuild({directory,mode,source:js,boundary,nameFor,renderer:'document',
        component:{framework,mobile,transform:plugin.transform}});
    } else {
      const result = await build({
        root:directory,configFile:false,envFile:false,publicDir:false,mode,logLevel:'silent',
        plugins:[plugin,boundary.plugin],
        define:{'process.env.NODE_ENV':JSON.stringify(mode),__VUE_OPTIONS_API__:true,
          __VUE_PROD_DEVTOOLS__:false,__VUE_PROD_HYDRATION_MISMATCH_DETAILS__:false},
        build:{write:false,minify:false,target:'es2022',sourcemap:'hidden',
          lib:{entry,name:'Spinon',formats:['iife'],fileName:()=>'app.js'},
          rolldownOptions:{experimental:{attachDebugInfo:'none'},
            output:{sourcemapPathTransform:source=>nameFor(source,directory)}}},
      });
      const output = result[0].output;
      const chunks = output.filter(item=>item.type==='chunk');
      [chunk] = chunks;
      demand(chunks.length===1 && chunk.isEntry && !chunk.imports.length && !chunk.dynamicImports.length &&
        chunk.map && !output.some(item=>item.type==='asset' && !item.fileName.endsWith('.map')),
        'BUILD','하나의 JS와 소스맵, App.css만 지원합니다.');
    }
  } catch (error) {
    if (boundary.failure) throw boundary.failure;
    if (!problem && error instanceof Diagnostic) throw error;
    if (!problem) {
      const info=error.errors?.[0] ?? error;
      const path=info.loc?.file ?? info.id;
      const name=typeof path==='string' && localName(isAbsolute(path) ? relative(directory,path) : path);
      if (name) {
        const loc=boundary.syntax.get(name) ?? (info.loc?.file===path ? {
          line:info.loc.line,column:Number.isInteger(info.loc.column) ? info.loc.column+1 : null,
        } : null);
        problem={file:name,line:loc?.line ?? null,column:loc?.column ?? null};
      }
    }
    throw new Diagnostic('BUILD','컴포넌트와 import 경로를 확인하세요.',problem ??
      {file:null,reason:String(error.message).replaceAll(directory+'/','').split('\n')[0].slice(0,180)});
  }
  const modules = moduleNames(chunk,directory,bundler);
  demand(modules.includes(file) && !modules.some(id=>id.includes('react-reconciler/')) &&
    modules.includes('spinon/renderer.mjs')===mobile,
    'BUILD','프레임워크별 호스트 구성이 맞지 않습니다.');
  const code=chunk.code, map=chunk.map.toString();
  const html=shell.replace('</body></html>','<script src="./app.js"></script></body></html>');
  const files = [['app.js',code],['app.js.map',map],mobile?['shell.html',shell]:['index.html',html]]
    .map(([name,data])=>({name,bytes:Buffer.byteLength(data),sha256:createHash('sha256').update(data).digest('hex')}));
  return {code,map,html,shell,css,report:{schemaVersion:1,platform,mode,framework,bundler,renderer:'document',
    files,modules,...boundary.result(),finishedAt:new Date().toISOString(),buildMs:Math.round(performance.now()-start)}};
}
