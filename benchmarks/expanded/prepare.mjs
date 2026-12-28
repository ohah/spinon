import assert from 'node:assert/strict';
import {cpSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const root=fileURLToPath(new URL('./',import.meta.url));
const out=resolve(process.argv[2]);
mkdirSync(out,{mode:0o700});
// 잠금 파일과 셸은 R04 입력을 그대로 사용한다. 생성물이나 설치 폴더를 가져오지 않는다.
const omit=['build','dist','node_modules','.gradle','.cxx','Pods','DerivedData','.git'];
cpSync(join(root,'../counter'),out,{recursive:true,filter:path=>
  !omit.includes(path.split('/').at(-1))&&!/\.(xcworkspace|xcodeproj)$|\/\.xcode\.env/.test(path)});
const copy=(source,destination=source)=>cpSync(join(root,source),join(out,destination));
for(const name of ['index.js','lynx.css','lynx.jsx','workload.js','spinon/App.css','spinon/App.jsx'])copy(name);
copy('workload.js','spinon/workload.js');
copy('../../assets/spinon-icon-192.png','spinon/icon.png');
const icon=readFileSync(join(out,'spinon/icon.png')).toString('base64');
writeFileSync(join(out,'icon.js'),'export default '+JSON.stringify('data:image/png;base64,'+icon)+';\n');
function replace(source,file,term,value){
  const input=readFileSync(source,'utf8');
  assert.equal(input.split(term).length,2);
  writeFileSync(join(out,file),input.replace(term,()=>value));
}
replace(join(root,'Counter.swift'),'ios/NativeCounter/Counter.swift','ICON_BYTES',icon);
replace(join(root,'MainActivity.java'),'android/views/src/main/java/dev/spinon/bench/views/MainActivity.java','ICON_BYTES',icon);
const observer='android/observer/src/main/java/dev/spinon/bench/observer/Observe.java';
replace(join(out,observer),observer,'findAccessibilityNodeInfosByText("Add")','findAccessibilityNodeInfosByText("Next")');
const lynx='android/lynx/src/main/java/dev/spinon/bench/lynx/';
copy('LocalImage.java',lynx+'LocalImage.java');
replace(join(out,lynx+'MainActivity.java'),lynx+'MainActivity.java','new LynxViewBuilder().build(this)',
  'new LynxViewBuilder().addBehavior(LocalImage.behavior()).build(this)');
const controller='ios/LynxCounter/Counter.swift';
replace(join(out,controller),controller,'        attach(counter)','        counter.imageFetcher = self\n        attach(counter)');
writeFileSync(join(out,controller),readFileSync(join(out,controller),'utf8')+'\n'+readFileSync(join(root,'LocalImage.swift'),'utf8'));
