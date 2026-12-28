// 별도 검사 프로세스에서만 macOS의 변경 알림을 전달하지 않는다. 실제 파일과 타이머는 그대로 둔다.
import {createRequire} from 'node:module';
import {basename} from 'node:path';
import assert from 'node:assert/strict';

assert.equal(process.platform,'darwin');
if(basename(process.argv[1]||'')==='main.mjs'){
  const load=createRequire(import.meta.resolve('vite'));
  const fsevents=load('fsevents');
  const watch=fsevents.watch;
  fsevents.watch=(path,listener)=>{
    console.error('macOS 파일 알림 차단');
    return watch(path,()=>{});
  };
}
