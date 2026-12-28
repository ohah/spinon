import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync,readFileSync,writeFileSync } from 'node:fs';
import { join,resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as sleep } from 'node:timers/promises';
import { browser,mobile } from './record-host.mjs';
import { simctl } from '../src/common.mjs';
import { digest } from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler='vite']=process.argv.slice(2);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
const root=resolve(dir);
mkdirSync(root,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run=(...args)=>JSON.parse(execFileSync(process.execPath,[cli,...args,'--json'],
  {stdio:['ignore','pipe','inherit'],encoding:'utf8'})).data;
const app=join(root,'app');
run('create',app,'--framework','vue');
const config=join(app,'spinon.json');
const enabled=bundler==='rspack';
writeFileSync(config,JSON.stringify({...JSON.parse(readFileSync(config)),storageId:'notes_1',
  ...(enabled?{networkOrigin:'http://127.0.0.1:31555'}:{})}));

for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const web=platform==='web',out=join(root,platform);
  writeFileSync(join(app,'App.vue'),`<script setup>
import {ref,onMounted} from 'vue'
const state=ref('조회 중')
const storage=globalThis.spinonStorage
const key='../테마'
const value='설정🍀'
const check=ok=>{if(!ok) throw Error('값 오류')}
async function expect(request,code){
  let name
  try{ await request }catch(e){name=e.name}
  check(name===code)
}
async function load(){
  try {
    check(typeof fetch === '${web || enabled?'function':'undefined'}')
    const [a,b,c]=await Promise.all([storage.get('a',key),storage.get('b',key),storage.get('a','빈 값')])
    state.value=a===null && b===null && c===null ? '처음' :
      a===value && b==='별도' && c==='' ? '복원 성공' :
      a===null && b==='별도' && c===null ? '다른 사용자 유지' : '불일치'
  }catch(e){ state.value='조회 실패 '+e.name }
}
async function update(){
  const previous=state.value
  state.value='처리 중'
  try {
    if(previous==='처음'){
      await expect(storage.get('',key),'TypeError')
      await expect(storage.set('a',key,5),'TypeError')
      const pending=Array.from({length:32},()=>storage.get('a',key))
      await expect(storage.get('a',key),'InvalidStateError')
      check((await Promise.all(pending)).every(item=>item===null))
      const [,,old,,current]=await Promise.all([storage.set('a',key,'이전'),storage.set('b',key,'별도'),
        storage.get('a',key),storage.set('a',key,value),storage.get('a',key)])
      check(old==='이전' && current===value)
      await storage.set('a','빈 값','')
      await storage.set('a','한도','🌱'.repeat(16384))
      check((await storage.get('a','한도')).length===32768)
      await expect(storage.set('a',key,'🌱'.repeat(16384)+'x'),'QuotaExceededError')
      check(await storage.get('a',key)===value)
      state.value='저장 성공'
    } else if(previous==='복원 성공'){
      await storage.clear('a')
      check(await storage.get('a','한도')===null && await storage.get('b',key)==='별도')
      state.value='사용자 삭제'
    } else if(previous==='다른 사용자 유지'){
      await storage.remove('b',key)
      await storage.remove('b',key)
      state.value='키 삭제'
    }
  }catch(e){ state.value='처리 실패 '+e.name }
}
onMounted(load)
${web ? 'function reload(){ location.reload() }':''}
</script>
<template>
  <div class="page">
    <p class="title">출석 설정</p>
    <p>{{state}}</p>
    <button @click="update">적용</button>
    ${web ? '<button @click="reload">새로 열기</button>':''}
  </div>
</template>`);
  const result=run('build','--bundler',bundler,'--platform',platform,'--project',app,'--out',out);
  const load=name=>readFileSync(join(out,name));
  for(const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=await host.start();
    function tap(rows,label) {
      const button=rows.find(r=>r.label===label && (r.tag==='button'||r.role?.endsWith('Button')));
      assert.ok(button?.enabled,label);
      const {x,y,width,height}=button.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    async function capture(stage,expected) {
      let rows;
      for (let i=0;i<20;i++) {
        await sleep(250);
        rows=host.observe('출석 설정');
        if (rows.some(r=>r.label===expected || /실패|불일치/.test(r.label))) break;
      }
      const file=join(root,platform+'-'+stage);
      writeFileSync(file+'.json',JSON.stringify({bundler,platform,rows},null,2)+'\n');
      host.capture(file+'.png');
      assert.ok(rows.some(r=>r.label===expected),stage+' '+rows.map(r=>r.label).join('|'));
      console.log(platform,stage,expected);
      return rows;
    }
    let rows=await capture('initial','처음');
    for(const [stage,changed,expected] of [['save','저장 성공','복원 성공'],['clear','사용자 삭제','다른 사용자 유지'],['remove','키 삭제','처음']]) {
      tap(rows,'적용');
      rows=await capture(stage,changed);
      if(web) tap(rows,'새로 열기');
      else if(platform==='android'){
        host.android('am','force-stop',device.app);
        host.android('am','start','-W','-n',device.app+'/dev.spinon.counter.SpinonActivity');
      } else {
        execFileSync('xcrun',[...simctl,'terminate',ios,device.app]);
        execFileSync('xcrun',[...simctl,'launch',ios,device.app]);
      }
      await sleep(650);
      rows=await capture(stage+'-restart',expected);
    }
  } finally {host.close();}
}
