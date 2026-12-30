// 같은 단일 문서 입력을 제품, 일반 미리보기, 시험 앱 조합으로 각각 서명해 검사한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {nativeBuild} from '../../../src/native.mjs';
import {binary} from './sources.mjs';

assert.equal(process.argv.length,3);
const output=resolve(process.argv[2]);
mkdirSync(output,{mode:0o700});
const reports=[];
for(const [name,dev,probe,cancel] of [
  ['product',false,'1','1'],['preview',true,'0','1'],
  ['probe',true,'1','0'],['fixture',true,'1','1']
]){
  Object.assign(process.env,{
    SPINON_CLI_WEIGHTED_TASKS:'0',SPINON_CLI_FRAME_PROBE:probe,
    SPINON_ENABLE_S08_IOS_CANCEL_FIXTURE_TEST:cancel
  });
  const directory=join(output,name);
  mkdirSync(directory);
  const {app}=nativeBuild('ios','globalThis.__isolated=true;',directory,dev,'<!doctype html><body></body>');
  const path=join(directory,app);
  execFileSync('codesign',['--verify','--strict',path],{stdio:'pipe'});
  const executable=binary(join(path,'Spinon'));
  reports.push({name,dev,probe,cancel,executable});
  console.log(name,executable.found);
}
writeFileSync(join(output,'isolation.json'),JSON.stringify(reports,null,2)+'\n');
