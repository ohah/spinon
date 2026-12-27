// 전용 AVD에 설치한 프로덕션 문서 앱에서 시스템 키와 화면 버튼을 별도로 확인한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { adb } from '../src/common.mjs';
import { mobile } from './record-host.mjs';

const [dir, out, serial, mode='history'] = process.argv.slice(2);
const load = file=>readFileSync(join(dir,file));
const pkg = JSON.parse(load('preview.json'));
const {platform,renderer,mode:build,bundler,files} = JSON.parse(load('report.json'));
assert.equal(platform,'android');
assert.equal(renderer,'document');
assert.equal(build,'production');
assert.match(serial,/^emulator-\d+$/);
assert.ok(['history','unmarked','disabled','duplicate'].includes(mode));
const shell = (...args)=>execFileSync(adb,['-s',serial,'shell',...args],{encoding:'utf8',timeout:10000}).trim();
assert.equal(shell('getprop','ro.kernel.qemu'),'1');
assert.match(pkg.id,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
assert.equal(shell('pm','list','packages',pkg.id),'');
const current = ()=>shell('dumpsys','window').split('\n').find(s=>s.includes('mCurrentFocus='));
const focused = ()=>current()?.includes(pkg.id+'/');
function back() {
  assert.equal(focused(),true);
  shell('input','keyevent','KEYCODE_BACK');
}
const app = mobile(platform,dir,pkg,serial);
const steps = [];
const save = (name,data)=>writeFileSync(join(out,name+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
mkdirSync(out,{mode:0o700});
let pid;
async function frame(stage, heading, action) {
  await sleep(600);
  assert.equal(focused(),true,stage+' 앱이 전면에 있어야 합니다.');
  assert.equal(shell('pidof',pkg.id),pid);
  const nodes=app.observe();
  save(stage,nodes);
  app.capture(join(out,stage+'.png'));
  assert.equal(nodes.filter(n=>n.label===heading && n.role==='android.widget.TextView').length,1,stage);
  steps.push([stage,heading]);
  if (action) {
    const matches=nodes.filter(n=>n.label===action && n.role==='android.widget.Button' && n.enabled);
    assert.equal(matches.length,1);
    const {x,y,width,height}=matches[0].frame;
    assert.equal(focused(),true);
    app.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
  }
}
try {
  const device=app.start();
  await sleep(300);
  pid=shell('pidof',pkg.id);
  assert.match(pid,/^\d+$/);
  await frame('initial','처음 목록','상세 열기');
  await frame('pushed','상세 42','상세 교체');
  await frame('replaced','상세 43');
  back();
  if (mode==='history') {
    await frame('returned','처음 목록','상세 열기');
    await frame('again','상세 42','목록으로');
    await frame('button','처음 목록');
    back();
  }
  await sleep(950);
  const front=current();
  assert.ok(front && !front.includes(pkg.id) && !front.includes('=null'),'시스템 기본 이동이 필요합니다.');
  save('result',{mode,bundler,device,pid,steps,foreground:false,
    native:createHash('sha256').update(load(pkg.app)).digest('hex'),files});
  console.log(mode,bundler,steps.map(s=>s[1]).join(' → '),'→ 전면 이탈');
} finally {
  app.close();
}
