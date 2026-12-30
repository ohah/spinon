// 지난 터치·표시·비동기 기록은 수집 당시의 버튼 처리기로만 재빌드한다.
import assert from 'node:assert/strict';
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {pathToFileURL} from 'node:url';
import {digest} from '../../../src/graph-files.mjs';
import {originalCli} from '../terminal/archive.mjs';

const buttons=new URL('./button-only.mjs.txt',import.meta.url);
export const buttonHash='8ea676d4af307585034a123e405356d5abf40a89dc5f58093bd088a527d53180';

export function buttonCli(temp){
  assert.equal(digest(readFileSync(buttons)),buttonHash);
  const main=originalCli(temp);
  copyFileSync(buttons,join(temp,'archive/packages/platform/src/touch.mjs'));
  return main;
}

export async function withButtonCli(run){
  const temp=mkdtempSync(join(tmpdir(),'spinon-button-only-'));
  try{return await run(buttonCli(temp));}
  finally{rmSync(temp,{recursive:true,force:true});}
}

export function rebuildTerminal(row){
  return withButtonCli(async main=>{
    // 빌더 자체도 수집 자료에 지문이 남는다. 그 파일을 바꾸지 않고 별도 트리에서 실행한다.
    const dir=new URL('../scripts/guard/terminal/',pathToFileURL(main));
    mkdirSync(dir,{recursive:true});
    const builder=new URL('build.mjs',dir);
    copyFileSync(new URL('../terminal/build.mjs',import.meta.url),builder);
    symlinkSync(new URL('../terminal/archive.mjs',import.meta.url),new URL('archive.mjs',dir));
    const {build}=await import(builder);
    return build(row);
  });
}
