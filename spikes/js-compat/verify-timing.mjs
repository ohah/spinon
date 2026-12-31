import { browserSession } from '../../packages/cli/scripts/browser-session.mjs';
// Chrome 기준 원본과 모바일 지속 세션 두 개를 같은 입력으로 대조한다.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdtempSync,readFileSync,rmSync,writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join,resolve } from 'node:path';

const [folder,android,ios]=process.argv.slice(2);
const webOnly=folder==='--web-only'&&process.argv.length===3;
const devices=process.env.SPINON_SIM_DEVICE_SET;
if(!webOnly){
  assert.ok(folder && devices);
  assert.match(android,/^emulator-\d+$/);
  assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
}
const {PATH,HOME,USER,TMPDIR}=process.env;
const run=(command,...args)=>execFileSync(command,args,{
  encoding:'utf8',timeout:40000,env:{PATH,HOME,USER,TMPDIR},
}).trim();
const input=readFileSync(new URL('user-timing.js',import.meta.url),'utf8');
const expected=JSON.parse(readFileSync(new URL(
  '../../spec/internal/evidence/j08-user-timing-2026-12-28/chrome.json',import.meta.url)));
assert.equal(expected.length,34);
await browserSession('spinon-timing',()=>['open','about:blank'],async browser=>{
  for (let i=0;i<3;i++) assert.deepEqual(JSON.parse(await browser('eval',input)),expected);
  console.log('Chrome',expected.length,3);
});
if(!webOnly)compareMobile();

function compareMobile(){
  const id='spinon-timing-'+randomUUID();
  const root=resolve(folder);
  const compare=(rows,oracle)=>{
    if (rows.length!==oracle.length) throw Error('count');
    for (const [idx,row] of rows.entries()) {
      if (JSON.stringify(row)!==JSON.stringify(oracle[idx])) throw Error(idx+' '+JSON.stringify(row));
    }
  };
  const dir=mkdtempSync(join(tmpdir(),'spinon-clock-'));
  const remote='/data/local/tmp/'+id;
  const adb=(...args)=>run('adb','-s',android,...args);
  let created=false;
  try {
    const path=join(dir,'input.js');
    writeFileSync(path,'('+compare+')('+input+','+JSON.stringify(expected)+')',{flag:'wx'});
    adb('shell','mkdir',remote);
    created=true;
    adb('push',join(root,'android-session'),remote+'/run');
    adb('push',path,remote+'/input.js');
    adb('shell','chmod','700',remote+'/run');
    for (let i=0;i<3;i++) {
      for (const target of ['ios','android']) {
        const line=target==='ios'
          ? run('xcrun','simctl','--set',devices,'spawn',ios,join(root,'ios-session'),'--user-timing',path)
          : adb('shell',remote+'/run','--user-timing',remote+'/input.js');
        assert.equal(line,'user_timing=pass capacity=1024 reuse=1 paused_clock=1 new_session=1');
        console.log(target,i+1,expected.length,line);
      }
    }
  } finally {
    rmSync(dir,{force:true,recursive:true});
    if (created) adb('shell','rm','-r',remote);
  }
}
