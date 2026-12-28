import assert from 'node:assert/strict';
import {copyFileSync,mkdirSync,readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

const [root,mode,build]=process.argv.slice(2);
assert.ok(root&&(mode==='--verify'||mode==='--record'&&build));
const actions=['start','pan','replace','fresh','removed'];
for(const platform of ['android','ios']){
  const out=join(root,platform);
  if(mode==='--record'){
    const folder=build+'-'+platform;
    const load=name=>readFileSync(join(build,platform,name));
    const {binary,files}=JSON.parse(readFileSync(join(folder,'build.json')));
    assert.equal(binary,digest(load(platform==='android'?'Spinon.apk':'Spinon.app/Spinon')));
    for(const file of files)assert.equal(file.sha256,digest(load(file.name)));
    mkdirSync(out);
    for(const name of ['build.json','steps.json',...actions.map(a=>a+'.png')])
      copyFileSync(join(folder,name),join(out,name));
  }
  const read=name=>readFileSync(join(out,name));
  const info=JSON.parse(read('build.json')),steps=JSON.parse(read('steps.json'));
  assert.equal(info.bundler,'vite');
  assert.equal(info.platform,platform);
  assert.equal(info.device.version,platform==='android'?'17':'iOS 26.2');
  assert.match(info.binary,/^[a-f0-9]{64}$/);
  assert.deepEqual(info.files.map(f=>f.name).sort(),['app.js','app.js.map','shell.html']);
  assert.deepEqual(steps.map(s=>s.action),actions);
  assert.ok(steps[0].frame.width>0&&steps[0].frame.height>0);
  for(const [i,s] of steps.entries()){
    assert.equal(s.label,i<2?'호출 0 0 0':i===2?'호출 1 0 0':'호출 1 0 1');
    assert.equal(s.target,i<2?'대상 0':'대상 81');
    assert.equal(s.button,i<2?'처음':'최종');
    assert.deepEqual(s.frame,steps[0].frame);
    assert.equal(read(s.action+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  }
  console.log(platform,'터치 보호 모듈을 포함한 앱의 입력 5단계 확인');
}
