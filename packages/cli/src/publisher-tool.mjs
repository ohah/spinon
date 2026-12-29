// Cargo가 같은 경로를 다시 쓰더라도 한 명령은 하나의 실행 파일만 사용한다.
import {constants,copyFileSync,mkdtempSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {isAbsolute,join,resolve} from 'node:path';
import {root,run} from './common.mjs';
import {checkExecution,failed} from './publisher-report.mjs';

function build(){
  const result=run('cargo',['build','--locked','-p','spinon-ota','--features','local-publisher',
    '--bin','spinon-publish','--message-format=json'],{cwd:root,timeout:180000});
  checkExecution(result.error);
  if(!result.ok)failed('BuildFailed',result.error);
  let binary;
  for(const line of result.out.split('\n')){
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
    copyFileSync(source,binary,constants.COPYFILE_EXCL|constants.COPYFILE_FICLONE);
    return {binary,close};
  }catch{
    close();
    failed('Prepare');
  }
}
