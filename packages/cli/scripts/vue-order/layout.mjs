import {cpSync, mkdirSync, rmSync, symlinkSync, writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {dirname, join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {writeApp} from './input.mjs';

const require=createRequire(import.meta.url);
const runtime=createRequire(require.resolve('@vue/runtime-dom'));
// 도구와 입력 파일을 유지하고 Vue 패키지의 실제 경로만 로더 앞뒤로 옮긴다.
export async function setup(base,root){
  const tool=join(base,'middle');
  const cli=join(tool,'packages/cli');
  const source=join(root,'packages/cli');
  mkdirSync(cli,{recursive:true});
  const loader='rspack-component.cjs';
  cpSync(join(source,'src'),join(cli,'src'),{recursive:true,filter:p=>p!==join(source,'src',loader)});
  // 이전 앱을 재빌드하는 검사기도 로더 파일을 링크로 공유한다.
  cpSync(join(source,'src',loader),join(tool,loader));
  symlinkSync(join(tool,loader),join(cli,'src',loader),'file');
  cpSync(join(source,'package.json'),join(cli,'package.json'));
  for(const dir of ['node_modules','tools','packages/cli/node_modules','packages/react']){
    symlinkSync(join(root,dir),join(tool,dir),'dir');
  }
  const link=join(cli,'src/node_modules/@vue');
  mkdirSync(dirname(link));
  for(const key of ['a','z']){
    for(const pkg of ['runtime-core','runtime-dom','reactivity','shared']){
      const name='@vue/'+pkg;
      const from=dirname(runtime.resolve(name+'/package.json'));
      cpSync(from,join(base,key,'node_modules',name),{recursive:true});
    }
  }
  const dir=join(base,'화면 구성');
  writeApp(dir);
  const write=(file,data)=>writeFileSync(join(dir,file),data);
  const {compileFramework}=await import(pathToFileURL(join(cli,'src/frameworks.mjs')));
  const build=async(key,platform,mode)=>{
    symlinkSync(join(base,key,'node_modules/@vue'),link,'dir');
    try{
      return await compileFramework(dir,platform,mode,'vue','rspack','same-button');
    }finally{rmSync(link);}
  };
  return {build,write};
}
