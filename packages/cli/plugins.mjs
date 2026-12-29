import { resolve } from 'node:path';
import { documentConfiguration } from './src/bundle.mjs';
import { demand,projectInfo } from './src/common.mjs';
import { digest } from './src/graph-files.mjs';
import { writeGraph,writeWebChunks } from './src/graph.mjs';

const identifier=v=>typeof v==='string' && v.length && v.trim()===v && v.isWellFormed() &&
  Buffer.byteLength(v)<=4096 && !/\p{Cc}/u.test(v);

// Rolldown은 호출자에게 가변 출력 객체를 준다. 플러그인이 본 원본과 맵만 저장한다.
function checkVite(config) {
  let files;
  const fingerprint=items=>JSON.stringify(items.map(item=>[
    item.fileName,item.type,digest(item.type==='chunk'?item.code:item.source),
  ]).sort(([a],[b])=>a<b?-1:a>b?1:0));
  config.plugins.push({
    name:'spinon-document-output',enforce:'post',
    generateBundle:{order:'post',handler(_,output) {
      demand(!files,'BUILD','Vite 설정은 한 빌드에만 사용할 수 있습니다.');
      files=fingerprint(Object.values(output));
    }},
  });
  return result=>{
    const groups=[result].flat();
    demand(files && groups.length===1 && Array.isArray(groups[0]?.output) &&
      files===fingerprint(groups[0].output),'BUILD','Vite가 생성한 청크와 소스맵이 일치하지 않습니다.');
  };
}

async function configure(bundler,{project,platform='web',applicationId,runtimeId,native=false}={}) {
  const web=platform==='web';
  demand(['web','android','ios'].includes(platform) && typeof native==='boolean' &&
    (web ? !native && applicationId===undefined && runtimeId===undefined :
      identifier(applicationId) && identifier(runtimeId)),
    'USAGE','웹 또는 앱과 런타임 식별자를 갖춘 모바일 대상을 사용하세요.');
  const app=projectInfo(project);
  demand(app.renderer==='document' && !app.framework,'USAGE','React 문서 앱이 필요합니다.');
  const start=performance.now();
  const {config,read}=await documentConfiguration(app.directory,platform,bundler,app.webButtonTaps);
  const verify=bundler==='vite'?checkVite(config):undefined;
  let used=false;
  async function write(result,directory) {
    demand(!used && typeof directory==='string' && directory.length,'USAGE','빌드마다 새 설정과 출력 경로가 필요합니다.');
    used=true;
    const out=resolve(directory);
    verify?.(result);
    const bundle=read(result);
    return web ? writeWebChunks(bundle,out,app.storageId,start)
      : writeGraph(bundle,out,applicationId,runtimeId,native?app:undefined,start);
  }
  return {config,write};
}

export const spinonVite=options=>configure('vite',options);
export const spinonRspack=options=>configure('rspack',options);
