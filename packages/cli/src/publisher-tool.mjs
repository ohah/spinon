// Cargo가 같은 경로를 다시 쓰더라도 한 명령은 하나의 실행 파일만 사용한다.
import {constants,copyFileSync,existsSync,mkdtempSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {isAbsolute,join,resolve} from 'node:path';
import {Diagnostic,root,run} from './common.mjs';
import {checkExecution,failed,publisherText,storageFull} from './publisher-report.mjs';

function build(){
  const result=run('cargo',['build','--locked','-p','spinon-ota','--features','local-publisher',
    '--bin','spinon-publish','--message-format=json'],{cwd:root,timeout:180000,encoding:'buffer'});
  checkExecution(result.error);
  if(!result.ok)failed('BuildFailed',result.error);
  let binary;
  const lines=publisherText(result.out,'BuildReport',result.error).split('\n');
  if(lines.at(-1)==='')lines.pop();
  for(const line of lines){
    let event;
    try{event=JSON.parse(line);}catch{failed('BuildReport',result.error);}
    if(event?.reason!=='compiler-artifact'||event.target?.name!=='spinon-publish'||
       !Array.isArray(event.target.kind)||!event.target.kind.includes('bin'))continue;
    if(binary||typeof event.executable!=='string'||!isAbsolute(event.executable))
      failed('BuildReport',result.error);
    binary=event.executable;
  }
  if(!binary)failed('BuildReport',result.error);
  return binary;
}

// 병렬 빌드가 같은 경로의 실행 파일을 바꾸는 동안 원본이 잠시 없을 수 있다.
// 실행 전의 복사에만 짧은 대기를 허용한다. 빌드와 저장소 명령은 반복하지 않는다.
function copyPublisher(source,folder,binary){
  const delays=[1,4,16,64];
  for(let attempt=0;;attempt++){
    try{
      copyFileSync(source,binary,constants.COPYFILE_EXCL|constants.COPYFILE_FICLONE);
      return;
    }catch(error){
      if(error.code!=='ENOENT'||error.path!==source||attempt>=delays.length||!existsSync(folder))throw error;
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,delays[attempt]);
    }
  }
}

export function openPublisher(){
  const source=build();
  let folder;
  const close=()=>{
    if(folder){
      try{rmSync(folder,{force:true,recursive:true});}
      catch{failed('Cleanup');}
      folder=undefined;
    }
  };
  try{
    folder=mkdtempSync(resolve(tmpdir(),'spinon-publisher-'));
    const binary=join(folder,process.platform==='win32'?'spinon-publish.exe':'spinon-publish');
    copyPublisher(source,folder,binary);
    return {binary,close};
  }catch(error){
    close();
    if(storageFull(error))throw new Diagnostic('TOOLCHAIN',
      '발행 도구를 복사할 임시 저장 공간이 부족합니다. 임시 폴더의 여유 공간과 할당량을 확인하세요.',{reason:'Prepare'});
    failed('Prepare');
  }
}
