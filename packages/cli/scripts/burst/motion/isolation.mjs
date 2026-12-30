// 각 조합을 별도 디렉터리에 빌드하고 최종 APK에서 시험용 클래스와 기록 경로를 검사한다.
import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {nativeBuild} from '../../../src/native.mjs';
import {dexReport} from './sources.mjs';

assert.equal(process.argv.length,3);
const output=resolve(process.argv[2]);
mkdirSync(output,{mode:0o700});
const reports={};
for(const [name,dev,probe,cancel,motion] of [
  ['product',false,'1','1','1'],
  ['preview',true,'0','1','2'],
  ['probe',true,'1','0','1'],
  ['cancel',true,'1','1','0']
]){
  Object.assign(process.env,{
    SPINON_CLI_WEIGHTED_TASKS:'0',SPINON_CLI_FRAME_PROBE:probe,
    SPINON_ENABLE_S08_ANDROID_CANCEL_FIXTURE_TEST:cancel,
    SPINON_ENABLE_S08_ANDROID_MOTION_FIXTURE_TEST:motion
  });
  const directory=join(output,name);
  mkdirSync(directory);
  const {app}=nativeBuild('android','globalThis.__isolated=true;',directory,dev,'<!doctype html><body></body>');
  const apk=dexReport(join(directory,app));
  reports[name]={dev,probe,cancel,motion,apk};
  console.log(name,apk.found);
}
writeFileSync(join(output,'isolation.json'),JSON.stringify(reports,null,2)+'\n');
