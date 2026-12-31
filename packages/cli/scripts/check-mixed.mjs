// SC-UI-001의 빈 문서 검사는 렌더러를 설치하기 전의 독립 세션에서만 실행한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {blankBrowser} from './blank-browser.mjs';
import {fileURLToPath} from 'node:url';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {adb,simctl} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

const [folder,bin,avd,ios]=process.argv.slice(2);
const target=resolve(folder);
const save=(name,bytes)=>writeFileSync(join(target,name),bytes,{flag:'wx'});
const json=(name,value)=>save(name,JSON.stringify(value,null,2)+'\n');
const load=name=>readFileSync(join(target,name),'utf8');
const source=readFileSync(new URL('./dom/mixed.js',import.meta.url),'utf8');
const v8=readFileSync(new URL('../../../tools/v8/v8-revision.txt',import.meta.url),'utf8').trim();
// 이미 보관한 두 기록만 당시의 수집기 원문과 대조한다.
const archive=new URL('../../../spec/internal/evidence/s08-ui-2026-12-28/empty',import.meta.url);
const archived=bin==='--verify'&&target===fileURLToPath(archive);
const oracle=digest(readFileSync(archived?new URL('./dom/mixed-2026-12-28.mjs.txt',import.meta.url):new URL(import.meta.url)));
const labels=['empty','root','left','span','middle','right','em','end','self','descendant','remove','restore'];
const revisions=[0,1,2,3,4,5,6,7,7,7,8,9];
const browserSteps=labels.map((label,i)=>[label,revisions[i]]);
const nativeSteps=labels.map((label,i)=>[label,String(i?revisions[i]+8:0),String(revisions[i])]);
const exec=(file,...args)=>execFileSync(file,args,{encoding:'utf8',timeout:30000,stdio:'pipe'}).trim();
function reference(){
  return blankBrowser('sc-ui',undefined,evaluate=>{
    const query='(()=>{'+source+'\nconst doc=document.implementation.createHTMLDocument("");'+
      'while(doc.firstChild)doc.removeChild(doc.firstChild);const result=compareDom(doc,true);result.later();'+
      'return {checks:result.checks,revisions:result.revisions,browser:navigator.userAgent,locale:navigator.language,'+
      'scale:devicePixelRatio,viewport:[innerWidth,innerHeight],dark:matchMedia("(prefers-color-scheme:dark)").matches};})()';
    return evaluate(query);
  });
}
function validate(web){
  assert.match(web.browser,/HeadlessChrome\/159\./);
  assert.deepEqual(web.revisions,browserSteps);
  assert.deepEqual(web.checks.map(([key])=>key),labels.slice(1));
  assert.deepEqual(web.checks.map(([,error])=>error),[null,null,null,null,null,null,null,
    'HierarchyRequestError','HierarchyRequestError',null,null]);
  const t=text=>[3,'#text',text,[]];
  const full=[1,'DIV','leftmiddlerightend',[t('left'),[1,'SPAN','middle',[t('middle')]],
    t('right'),[1,'EM','end',[t('end')]]]];
  for(const i of [6,7,8,10])assert.deepEqual(web.checks[i][2],full);
  assert.equal(web.checks[9][2][2],'leftmiddleright');
  return web.checks;
}
function input(checks){
  return source+'\n;(()=>{const value=compareDom(document,true);value.later();'+
    'if(JSON.stringify(value.checks)!=='+JSON.stringify(JSON.stringify(checks))+') throw Error("SC-UI-001 tree");'+
    'if(JSON.stringify(value.revisions)!=='+JSON.stringify(JSON.stringify(nativeSteps))+') throw Error("SC-UI-001 revision");})();\n';
}
function execute(binary,check){
  const android=(...args)=>exec(adb,'-s',avd,...args);
  if(binary==='ios')return exec('xcrun',...simctl,'spawn',ios,resolve(bin,'ios-session'),'--browser-apis',check);
  const dir=android('shell','mktemp -d /data/local/tmp/spinon-tree.XXXXXXXX');
  assert.match(dir,/^\/data\/local\/tmp\/spinon-tree\.[a-zA-Z0-9]{8}$/);
  try{
    android('push',resolve(bin,'android-session'),dir+'/session');
    android('push',check,dir+'/check.js');
    android('shell','chmod','700',dir+'/session');
    return android('shell',dir+'/session','--browser-apis',dir+'/check.js');
  }finally{
    android('shell','rm','-f',dir+'/session',dir+'/check.js');
    android('shell','rmdir',dir);
  }
}
const platforms=['android','ios'];
const runs=[1,2];
if(bin!=='--verify'){
  assert.match(avd,/^emulator-\d+$/);
  assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
  assert.ok(process.env.SPINON_SIM_DEVICE_SET);
  mkdirSync(target,{mode:0o700});
  for(const run of runs) json('chrome-'+run+'.json',await reference());
  const check=input(validate(JSON.parse(load('chrome-1.json'))));
  save('case.js',check);
  for(const platform of platforms) {
    for(const run of runs)save(platform+'-'+run+'.log',execute(platform,join(target,'case.js'))+'\n');
    const binary=digest(readFileSync(resolve(bin,platform+'-session')));
    json(platform+'.json',{binary,v8,revisions:nativeSteps,input:digest(check)});
  }
}
const web=JSON.parse(load('chrome-1.json'));
const checks=validate(web);
assert.deepEqual(JSON.parse(load('chrome-2.json')),web);
assert.equal(load('case.js'),input(checks));
for(const platform of platforms){
  const info=JSON.parse(load(platform+'.json'));
  assert.match(info.binary,/^[0-9a-f]{64}$/);
  assert.equal(info.v8,v8);
  assert.equal(info.input,digest(load('case.js')));
  assert.deepEqual(info.revisions,nativeSteps);
  for(const run of runs)assert.equal(load(platform+'-'+run+'.log'),'browser_apis=matched\n');
}
const trees=checks.map(([label,,tree])=>[label,digest(JSON.stringify(tree))]);
const record={scenario:'SC-UI-001',version:'0.1.0-draft',source:digest(source),oracle,trees};
if(bin!=='--verify')json('result.json',record);
assert.deepEqual(JSON.parse(load('result.json')),record);
console.log('SC-UI-001 빈 문서 6회, 트리 11개 및 변경 번호 12개 확인');
