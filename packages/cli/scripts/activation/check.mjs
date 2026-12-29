import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {randomBytes} from 'node:crypto';
import {copyFileSync,existsSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {compile} from '../../src/bundle.mjs';
import {root,simctl,v8} from '../../src/common.mjs';
import {digest} from '../../src/graph-files.mjs';

const [path,id,bundler,first='button',mode,events]=process.argv.slice(2);
const names=mode==='--names';
assert.ok(!mode||mode==='--queue'||names);
assert.ok(!names||(!events&&first==='button'));
assert.ok(!events||events==='--dom');
assert.ok(['button','link'].includes(first));
assert.ok(path&&process.env.SPINON_SIM_DEVICE_SET&&['vite','rspack'].includes(bundler));
assert.match(id,/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i);
const out=resolve(path);
const source=fileURLToPath(new URL('./',import.meta.url));
const target=resolve(process.env.CARGO_TARGET_DIR||join(root,'target'));
const run=(cmd,...args)=>execFileSync(cmd,args,{encoding:'utf8',timeout:1200000,cwd:root,
  env:{...process.env,IPHONEOS_DEPLOYMENT_TARGET:'18.0',CARGO_PROFILE_RELEASE_PANIC:'abort'},stdio:['ignore','pipe','inherit']}).trim();
const sim=(action,...args)=>run('xcrun',...simctl,action,id,...args);
const bundle='dev.spinon.activation.p'+randomBytes(8).toString('hex');
assert.ok(!sim('listapps').includes(bundle));
const app=join(out,'Spinon.app'),plist=join(app,'Info.plist');
mkdirSync(out,{mode:0o700});
mkdirSync(app);
const project=names?resolve(source,'../button-name'):events?join(out,'source'):source;
if(events){
  mkdirSync(project);
  for(const file of ['App.css','spinon.json','App.jsx']){
    copyFileSync(join(source,file==='App.jsx'?'Button.jsx':file),join(project,file));
  }
}
const {code,shell,report}=await compile(project,'ios','production',bundler,false,'document');
const literal=(name,value)=>{
  assert.ok(!value.includes(')SPINON"'));
  return 'static constexpr char '+name+'[] = R"SPINON('+value+')SPINON";\n';
};
writeFileSync(join(out,'renderer.inc'),literal('kRenderer',code)+literal('kShell',shell));
copyFileSync(join(root,'spikes/js-compat/counter-app/Info.plist'),plist);
for(const [key,value] of [['Identifier',bundle],['Name','스피논'],['Executable','Spinon']]){
  run('plutil','-replace','CFBundle'+key,'-string',value,plist);
}
const revision=readFileSync(join(root,'tools/v8/v8-revision.txt'),'utf8').trim();
assert.equal(run('git','-C',v8,'rev-parse','HEAD'),revision);
run('cargo','build','--locked','--release','--target','aarch64-apple-ios-sim','-p','spinon-ffi','--features','c04-runtime-gpu');
const sdk=run('xcrun','--sdk','iphonesimulator','--show-sdk-path');
const frameworks=['Metal','QuartzCore','UIKit','CoreText','CoreGraphics','BrowserEngineCore','CoreFoundation','Foundation'];
run('xcrun','--sdk','iphonesimulator','clang++','-target','arm64-apple-ios18.0-simulator','-isysroot',sdk,
  ...(mode==='--queue'?['-DSPINON_TEST_LATE_ACTION=1']:[]),'-fobjc-arc','-DSPINON_ENABLE_C04_RUNTIME_GPU=1','-I'+out,'-std=c++20','-O2','-fPIC',
  '-I'+join(v8,'include'),'-Inative/v8/include','-Icrates/spinon-ffi/include','native/v8/src/spinon_v8.cc',
  names?join(project,'names.mm'):join(source,'activate.mm'),join(target,'aarch64-apple-ios-sim/release/libspinon_ffi.a'),
  join(v8,'out/boson-ios-sim/obj/libv8_monolith.a'),...frameworks.flatMap(f=>['-framework',f]),'-o',join(app,'Spinon'));
run('codesign','-s','-',app);
sim('install',app);
try {
  const file=join(sim('get_app_container',bundle,'data'),'Documents/activation.json');
  sim('launch',bundle,first+'-first');
  for(let i=0;i<100&&!existsSync(file);i++) await sleep(250);
  sim('io','screenshot',join(out,'result.png'));
  const rows=JSON.parse(readFileSync(file,'utf8'));
  const native=digest(readFileSync(join(root,'packages/cli/native/ios.mm')));
  const eventSource=events?digest(readFileSync(join(source,'Button.jsx'))):undefined;
  writeFileSync(join(out,'result.json'),JSON.stringify({bundler,first,mode,events,eventSource,revision,native,files:report.files,rows},null,2)+'\n');
  console.log(bundler,JSON.stringify(rows));
  if(names){
    assert.deepEqual(rows,['Continue',null,null,'Fallback','Space','','Named'].map((name,i)=>({
      label:'단계 '+i+' 호출 '+Number(i!==0),names:name===null?[]:[name],
      ...(i<3?{accepted:i===0}:{}),
    })));
  } else assert.deepEqual(rows,[
    ...(mode?[{saved:false,count:'누계 0 0'}]:[]),
    {name:first==='link'?'이전 링크':'이전 버튼',count:'누계 0 0',accepted:false},
    {name:first==='link'?'이전 버튼':'이전 링크',count:'누계 0 0',accepted:false},
    {name:'비활성',count:'누계 0 0',accepted:false},
    {name:'새 버튼',count:'누계 0 0',accepted:true},
    {name:'새 버튼',count:'누계 1 0',accepted:false},
    {name:'새 링크',count:'누계 1 0',accepted:true},
    {count:'누계 1 1'},
  ].map(item=>events?{...item,count:item.count+(item.count==='누계 1 1'?' 2':item.count.startsWith('누계 1 ')?' 1':' 0')}:item));
} finally {sim('uninstall',bundle);}
