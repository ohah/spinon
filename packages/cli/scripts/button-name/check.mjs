import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync,mkdirSync,copyFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {adb,simctl} from '../../src/common.mjs';
import {digest} from '../../src/graph-files.mjs';

const [dir,base,inspection,android,ios,socket]=process.argv.slice(2);
const output=resolve(dir);
const input=['App.jsx','App.css','spinon.json','web.mjs','../record-host.mjs','names.mm','../android-link/Inspector.java','../activation/check.mjs'];
const source=Object.fromEntries(input.map(name=>[name,digest(readFileSync(new URL(name,import.meta.url)))]));
const run=(file,...args)=>execFileSync(file,args,{encoding:'utf8',stdio:'pipe',timeout:30000}).trim();
const expected=['Continue',null,null,'Fallback','Space','','Named'];
const label=i=>'단계 '+i+' 호출 '+Number(i!==0);
const names=i=>expected[i]===null?[]:[expected[i]];
const raw=name=>readFileSync(join(output,name));
const text=name=>raw(name).toString('utf8');
const json=name=>JSON.parse(text(name));
const png=name=>assert.equal(raw(name).subarray(0,8).toString('hex'),'89504e470d0a1a0a');

if(base!=='--verify'){
  assert.ok(inspection&&socket&&process.env.SPINON_SIM_DEVICE_SET);
  assert.match(android,/^emulator-\d+$/);
  assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
  mkdirSync(output,{mode:0o700});
  const cmd=(...args)=>run(adb,'-s',android,'shell',...args);
  const apple=(...args)=>run('xcrun',...simctl,...args);
  const device=JSON.parse(run(process.env.IDB||'idb','--companion',socket,'describe','--json'));
  assert.equal(device.udid,ios);
  assert.equal(device.target_type,'simulator');
  const screen=device.screen_dimensions;
  const metadata={scenario:'SC-A11Y-001',version:'0.1.0-draft',source,node:process.versions.node,
    android:{version:cmd('getprop','ro.build.version.release'),sdk:cmd('getprop','ro.build.version.sdk'),
      scale:Number(cmd('wm','density').match(/\d+/g).at(-1))/160,size:cmd('wm','size'),
      locale:cmd('getprop','persist.sys.locale')||cmd('getprop','ro.product.locale'),night:cmd('cmd','uimode','night')},
    ios:{version:device.os_version,model:device.name,scale:screen.density,
      size:[screen.width_points,screen.height_points],locale:apple('spawn',ios,'defaults','read','NSGlobalDomain','AppleLocale'),
      appearance:apple('ui',ios,'appearance')},
    apk:digest(readFileSync(join(base,'android/Spinon.apk'))),
    inspector:digest(readFileSync(join(inspection,'Inspector.apk'))),
    binary:digest(readFileSync(base+'-ios/Spinon.app/Spinon'))};
  writeFileSync(join(output,'metadata.json'),JSON.stringify(metadata,null,2)+'\n');
  const copy=(folder,file,name=file)=>copyFileSync(join(folder,file),join(output,name));
  for(const platform of ['web','android']){
    copy(base,platform+'.json');
    for(const f of json(platform+'.json').data.files)
      assert.equal(digest(readFileSync(join(base,platform,f.name))),f.sha256);
  }
  for(const item of ['focus.json','browser.json',...expected.flatMap((_,i)=>[i+'.txt',i+'.png'])])
    copy(base+'-web',item);
  copy(inspection,'observation.txt');
  copy(inspection,'end.png','android.png');
  for(const extension of ['json','png']) copy(base+'-ios','result.'+extension,'ios.'+extension);
}

const info=json('metadata.json');
// 28일과 29일에 보관한 네 원본만 공통 브라우저 수집기 도입 전의 지문을 쓴다.
const recorded=base==='--verify'?digest(raw('metadata.json')):null;
const beforeActivation=[
  '59bfbe4d11e68f3270c447cf62e88b97164714c040b942bd1f599153e5c78b71',
  '8e9f8cda592bc1e607fbac701c37d5680d290c6cba81bf59b4b2643319bab1ce',
].includes(recorded);
if(beforeActivation)source['../activation/check.mjs']='04ecd2ef294a09ce4b384cce4083759839d37db457c12cbbb75cd193bb3ef9d3';
if(beforeActivation||[
  'f95cd322ee68dde00aaed2abe476ab388bafceb0b30ec6269aba391ddc42bee8',
  'cfde5278fe3811a0143bc3108f0c8a945860f00d86313a27fbac3d912826acbe',
].includes(recorded)){
  source['web.mjs']='a5ae80de8024a7757c350cbf6148deeef2412481b327933eae63791dcd52aa0d';
  delete source['../record-host.mjs'];
}
assert.deepEqual(info.source,source);
assert.equal(info.scenario,'SC-A11Y-001');
assert.equal(info.version,'0.1.0-draft');
assert.equal(info.android.sdk,'37');
assert.equal(info.ios.version,'iOS 26.2');
for(const hash of [info.apk,info.inspector,info.binary])assert.match(hash,/^[a-f0-9]{64}$/);
const bundler=json('ios.json').bundler;
assert.ok(['vite','rspack'].includes(bundler));
for(const platform of ['android','web']){
  const {ok,data}=json(platform+'.json');
  assert.ok(ok&&data.platform===platform&&data.bundler===bundler);
  assert.equal(data.files.length,3);
  for(const f of data.files)assert.match(f.sha256,/^[a-f0-9]{64}$/);
}
assert.match(json('browser.json').browser,/HeadlessChrome\/159\./);
assert.deepEqual(json('focus.json'),['button','Continue',false]);
for(const i of expected.keys()){
  const tree=text(i+'.txt');
  assert.ok(tree.includes(label(i))&&!tree.includes('[disabled]'));
  assert.deepEqual(Array.from(tree.matchAll(/- button(?: "([^"]*)")?/g),m=>m[1]??''),names(i));
  png(i+'.png');
}
const rows=json('ios.json').rows;
assert.deepEqual(rows,expected.map((_,i)=>({label:label(i),names:names(i),...(i<3?{accepted:i===0}:{})})));
const [trace,code]=text('observation.txt').trim().split(/\r?\n/);
assert.equal(code,'INSTRUMENTATION_CODE: 0');
const first=Array.from(trace.matchAll(/first=\[([^\]]*)\]/g),m=>m[1]);
assert.equal(first.length,7);
const checks=expected.map((name,i)=>label(i)+' first=['+first[i]+']'+(' ['+name+']').repeat(3)+
  (i===0?' action=1':i<3?' stale=0':''));
assert.equal(trace,'INSTRUMENTATION_RESULT: observation='+checks.join(' '));
png('android.png');
png('ios.png');
console.log(bundler,'접근성 21단계, Android 최초 조회 차이',expected.filter((value,i)=>String(value)!==first[i]).length);
