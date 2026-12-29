import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';

const [dir,mode]=process.argv.slice(2);
assert.ok(dir&&['on','off','mobile'].includes(mode));
mkdirSync(dir,{mode:0o700});
const load=name=>readFileSync(new URL('../gesture/'+name,import.meta.url),'utf8');
// 수동 등록과 마지막 해제를 비교할 때에는 문서 앱의 기본 등록을 끈다.
const config=JSON.parse(load('spinon.json'));
if(mode!=='mobile')config.webButtonTaps='browser';
writeFileSync(join(dir,'spinon.json'),mode==='mobile'?load('spinon.json'):JSON.stringify(config));
writeFileSync(join(dir,'App.css'),load('App.css'));
const trace=`
let first;
window.addEventListener('pointerdown',event=>{
  if(event.isPrimary)first=event.target.closest('button');
},true);
window.addEventListener('click',event=>{
  const same=event.target.closest('button')===first;
  const id=event.pointerId;
  setTimeout(()=>window.trace?.push(['result',event.isTrusted,id,same,event.defaultPrevented]),0);
},true);
`;
const start=`
import {guardButtonTaps} from '@spinon/platform/touch';
const stop=guardButtonTaps();
const again=guardButtonTaps();
stop();
stop();
`;
writeFileSync(join(dir,'App.jsx'),(mode==='mobile'?'':trace)+start+(mode==='off'?'again();\n':'')+load('App.jsx'));
