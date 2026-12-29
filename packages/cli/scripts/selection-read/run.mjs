// 한 줄 입력의 사용자 편집과 커서만 옮긴 경우를 같은 앱에서 구분한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as wait} from 'node:timers/promises';
import {digest} from '../../src/graph-files.mjs';
import {browser,mobile} from '../record-host.mjs';
import {ranges} from './bounds.mjs';

const [phase,platform,path,record,id,socket]=process.argv.slice(2);
assert.ok(['before','after'].includes(phase));
assert.ok(['web','android','ios'].includes(platform));
const web=platform==='web';
if(platform==='android')assert.match(id,/^emulator-\d+$/);
if(platform==='ios')assert.ok(process.env.SPINON_SIM_DEVICE_SET&&socket);
const dir=resolve(path);
const bytes=f=>readFileSync(join(dir,f));
const report=JSON.parse(bytes('report.json'));
assert.equal(report.platform,platform);
for(const f of report.files){
  assert.equal(digest(bytes(f.name)),f.sha256);
  assert.equal(bytes(f.name).length,f.bytes);
}
mkdirSync(record);
const save=(file,data)=>writeFileSync(join(record,file+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
const host=web?await browser(bytes):mobile(platform,dir,JSON.parse(bytes('preview.json')),id,socket);
const apple=(...args)=>execFileSync(process.env.IDB||'idb',['--companion',socket,'ui',...args],{timeout:30000});
const field=rows=>rows.find(r=>r.label==='Code');
async function observe(step){
  let rows;
  for(let i=0;i<12;i++){
    await wait(i?250:850);
    rows=host.observe('Selection',{focus:true});
    if(field(rows)&&rows.some(r=>r.label?.startsWith('Live ')&&r.label!=='Live -'))break;
  }
  const screen=join(record,step+'.png');
  host.capture(screen);
  const data={rows,png:digest(readFileSync(screen))};
  if(web){
    data.snapshot=digest(readFileSync(screen+'.txt'));
    data.selection=host.evaluate('(()=>{const e=document.getElementById("code");return [e.value,e.selectionStart,e.selectionEnd,e.selectionDirection]})()');
  }
  save(step,data);
  console.log(platform,step,field(rows)?.value,rows.filter(r=>r.label?.match(/^(State|Input|Request|Live) /)).map(r=>r.label));
  assert.ok(field(rows));
  return rows;
}
try{
  const device=await host.start();
  const binary=web?undefined:digest(bytes(platform==='android'?'Spinon.apk':'Spinon.app/Spinon'));
  save('build',{phase,platform,device,report,binary});
  if(web)save('bounds',host.evaluate('('+ranges.toString()+')()'));
  const rows=await observe('ready');
  const {x,y,width,height}=field(rows).frame;
  host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
  await wait(760);
  for(const key of ['0','7','left','2','9']){
    if(web){
      if(key==='left')host.press('ArrowLeft');
      else host.insert(key);
    }else if(platform==='android'){
      host.android('input',...(key==='left'?['keyevent','21']:['text',key]));
    }else if(key==='left')apple('key','80');
    else apple('text',key);
    await observe('key-'+key);
  }
}finally{await host.close();}
