import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync,readFileSync,writeFileSync } from 'node:fs';
import { join,resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { browser,mobile } from './record-host.mjs';
import { simctl } from '../src/common.mjs';

const [dir,android,ios,socket,mode,bundler='vite']=process.argv.slice(2);
assert.ok([undefined,'--baseline','--frames','--errors'].includes(mode));
assert.ok(['vite','rspack'].includes(bundler));
const errors=mode==='--errors';
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET);
const root=resolve(dir);
mkdirSync(root,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const project=join(root,'app');
const run=(...args)=>execFileSync(process.execPath,[cli,...args,'--json'],{stdio:['ignore','pipe','inherit']});
run('create',project,'--framework','vue');
writeFileSync(join(project,'App.vue'),`<script setup>
import {ref} from 'vue'
const status=ref('대기 중')
${errors ? readFileSync(new URL('./error-input.js',import.meta.url),'utf8') : mode==='--frames' ? readFileSync(new URL('./frame-input.js',import.meta.url),'utf8') : `setTimeout(()=>status.value='갱신 완료',2400)
function save() {
  status.value='저장됨'
  const start=performance.now()
  setTimeout(()=>status.value=performance.now()-start>=3600?'복귀 성공':'조기 만료',2000)
}`}
</script>
<template>
  <div class="page">
    <p class="title">출석 기록</p>
    <p>{{ status }}</p>
    <button :disabled="status!=='${errors?'대기 중':'갱신 완료'}'" @click="save">저장</button>
  </div>
</template>`);
for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const out=join(root,platform);
  run('build','--bundler',bundler,'--platform',platform,'--project',project,'--out',out);
  const load=name=>readFileSync(join(out,name));
  const web=platform==='web';
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=await host.start();
    const tick=Date.now();
    const snapshot=async (label,allowed)=>{
      let rows,button,status;
      for (let i=0;i<20;i++) {
        rows=host.observe();
        button=rows.find(r=>r.label==='저장' && (r.tag==='button'||r.role?.endsWith('Button')));
        status=rows.find(r=>allowed.includes(r.label) || (errors && r.label?.startsWith('실패 ')))?.label;
        if (button && status) break;
        await sleep(150);
      }
      assert.ok(button && status,platform+' '+label);
      const time=Date.now()-tick;
      console.log(platform,label,time,status,button.enabled);
      writeFileSync(join(root,platform+'-'+label+'.json'),JSON.stringify({time,status,button,rows},null,2)+'\n');
      host.capture(join(root,platform+'-'+label+'.png'));
      return {status,button};
    };
    const initial=await snapshot('initial',['대기 중']);
    if (errors) {
      assert.equal(initial.button.enabled,true);
      const {x,y,width,height}=initial.button.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
      const done=await snapshot('events',['오류 처리 성공']);
      assert.equal(done.status,'오류 처리 성공');
      assert.equal(done.button.enabled,false);
      continue;
    }
    assert.equal(initial.button.enabled,false);
    // 앱 실행과 첫 표시는 별개다. 첫 관찰 이후에도 타이머 만료 시간을 보장한다.
    await sleep(4000);
    const changed=await snapshot('timer',['갱신 완료','대기 중']);
    if (mode==='--baseline' && !web) continue;
    assert.equal(changed.status,'갱신 완료');
    assert.equal(changed.button.enabled,true);
    if (web) continue;
    const {x,y,width,height}=changed.button.frame;
    const point=[x+width/2,y+height/2].map(n=>String(Math.round(n)));
    host.tap(...point);
    await sleep(350);
    if (platform==='ios') {
      const {PATH,USER,HOME,TMPDIR,IDB}=process.env;
      execFileSync(IDB||'idb',['--companion',socket,'ui','button','HOME'],
        {env:{PATH,USER,HOME,TMPDIR},timeout:15000,stdio:'pipe'});
      await sleep(4200);
      execFileSync('xcrun',[...simctl,'launch',ios,device.app]);
    } else {
      host.android('input','keyevent','3');
      await sleep(4200);
      host.android('am','start','-n',device.app+'/dev.spinon.counter.SpinonActivity');
    }
    await sleep(900);
    const resumed=await snapshot('resumed',['복귀 성공','조기 만료']);
    assert.equal(resumed.status,'복귀 성공');
    assert.equal(resumed.button.enabled,false);
  } finally { host.close(); }
}
