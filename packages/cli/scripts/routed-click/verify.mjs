// 실제 이동 횟수와 방문 기록, DOM 전파와 어댑터 호출을 한 화면에서 판정한다.
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {sources,runtime} from './source.mjs';
import {expected,targets} from './expected.mjs';

assert.equal(process.argv.length,3);
const root=resolve(process.argv[2]);
// 임시 복사본을 검사할 때도 모바일 빌드 15개가 모두 원본과 같아야 이전 렌더러로 대조한다.
const builds=['mount-before','before-react-vite-android','before-react-vite-ios'];
for(const name of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
  for(const platform of ['android','ios'])builds.push([name,bundler,platform].join('-'));
}
const archive=digest(builds.sort().map(key=>digest(readFileSync(join(root,key,'build.json')))).join(''))
  ==='26291fcd783304b4ea396371fce0b82d2b84851ccfb7b6b81fbd6a7fe821789a';
function recordedRuntime(framework){
  const hashes=runtime(framework);
  if(archive)hashes['packages/renderer/src/document.mjs']='1590d94a40deb620f85fb19d1b4734cc506a5f71b575a4d44c951d69374272f5';
  // 15개 빌드의 원본을 모두 확인한 뒤 입력 이벤트를 연결하기 전의 소스로 비교한다.
  if(archive){
    hashes['native/v8/src/spinon_abort_facade.inc']='fe3b2d490ed79b2a1c21b5de22679c37a04da96cadf5f6c4c82f4e81d1e59a1c';
    hashes['native/v8/src/spinon_dom_events.inc']='0ad200ce0b0a50df3283f59f639cf66b46154b79755602be737be1048ce28b75';
    hashes['packages/'+framework+'/src/document.mjs']={
      react:'9ae5819391bd03f6061751ad12912c648d6dc84425986b4f35be1c7e4019e80e',
      vue:'d16ddcf86fe64723230a1c2dda6dd27545bcdf077838f5e542951639d588f7ec',
      svelte:'afe8bcf9def3192688bae12e1baac4f1735685a11ea604cae13f7b893e2e4e45',
    }[framework];
  }
  return hashes;
}
// 07635add7의 처리기와 입력 경로다. 링크는 문서 리스너를 거치지 않았다.
const previous={
  'native/v8/src/spinon_abort_facade.inc':'c92bef3173f819192e9e3dcaa185888de481dd233b15c27613fc378ff1a583e3',
  'native/v8/src/spinon_dom_events.inc':'92ca333a70d7be93b680970d8751185878732c701b047b2ec4c8e3706293600b',
  'packages/react/src/document.mjs':'76e87e5a6fae888175a8b109de4597bc9f4775dce2495b61c771a9c320c71469',
};
const before=[
  'Log 0 - 0 / 0 0','Log 1 M 1 /news 1 1','Log 2 M 2 /news 2 1','Log 3 CMDF 3 /news 3 1',
  'Log 4 M 4 /news 4 1','Log 5 M 5 /news 5 1','Log 6 CMDF 6 /news 5 1','Log 7 M 7 /news 6 1',
];
const platforms=['web','android','ios'],devices=new Map(),files=new Map(),apps=new Set();
let total=0;
function inspect(framework,bundler,platform,old=false){
  const web=platform==='web',android=platform==='android';
  const key=(old?'before-':'')+framework+'-'+bundler;
  const dir=join(root,key+'-'+platform);
  const names=[];
  function read(name){
    names.push(name);
    return readFileSync(join(dir,name));
  }
  const build=JSON.parse(read('build.json'));
  assert.equal(build.platform,platform);
  assert.equal(build.framework,framework);
  assert.equal(build.bundler,bundler);
  assert.deepEqual(build.inputs,sources(framework).hashes);
  assert.deepEqual(build.files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
  for(const f of build.files){
    assert.match(f.sha256,/^[a-f0-9]{64}$/);
    assert.ok(Number.isSafeInteger(f.bytes)&&f.bytes>0);
  }
  const {app,...device}=build.device;
  if(!devices.has(platform))devices.set(platform,device);
  assert.deepEqual(device,devices.get(platform));
  if(web){
    assert.match(device.version,/HeadlessChrome\/159\./);
    assert.equal(app,undefined);
    assert.equal(build.runtime,undefined);
    assert.equal(build.binary,undefined);
  }else{
    assert.equal(device.version,android?'17':'iOS 26.2');
    if(android)assert.equal(device.sdk,'37');
    assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
    assert.ok(!apps.has(app));
    apps.add(app);
    assert.match(build.binary,/^[a-f0-9]{64}$/);
    assert.deepEqual(build.runtime,{...recordedRuntime(framework),...(old?previous:{})});
  }
  const group=key+(web?'-web':'');
  if(!files.has(group))files.set(group,build.files);
  assert.deepEqual(files.get(group),build.files);
  const [w,h]=device.viewport.map(n=>Math.round(n*device.scale));
  const labels=old?before:expected;
  assert.equal(labels.length,targets.length+1);
  for(const [n,line] of labels.entries()){
    const {tree,png,snapshot}=JSON.parse(read(n+'.json'));
    const bytes=read(n+'.png');
    assert.equal(digest(bytes),png);
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.deepEqual([bytes.readUInt32BE(16),bytes.readUInt32BE(20)],[w,h]);
    const controls=web?tree.filter(row=>row.tag!=='div'):
      tree.filter(row=>row.label&&row.role!=='AXApplication');
    assert.deepEqual(controls.map(row=>row.label),['Routing',line,'Visit','Return'],dir+'/'+n);
    assert.deepEqual(controls.map(row=>row.tag??row.role),web?['p','p','a','button']:
      android?['android.widget.TextView','android.widget.TextView','android.widget.TextView','android.widget.Button']:
        ['AXStaticText','AXStaticText','AXLink','AXButton']);
    for(const row of controls){
      const {x,y,width,height}=row.frame;
      assert.equal(row.enabled,true);
      assert.ok(width>0&&height>0&&x>=0&&y>=0&&x+width<=(android?w:device.viewport[0])&&
        y+height<=(android?h:device.viewport[1]));
    }
    if(web){
      const text=read(n+'.png.txt');
      assert.equal(digest(text),snapshot);
      assert.ok(text.includes('StaticText "'+line+'"'));
      assert.ok(text.includes('link "Visit"')&&text.includes('button "Return"'));
    }else assert.equal(snapshot,undefined);
    total++;
  }
  if(group==='svelte-vite'&&android){
    const ids=['visit','back'];
    assert.deepEqual(JSON.parse(read('order.json')),{sha256:build.files[0].sha256,status:'ok',
      steps:[['batch',26,ids],['query','visit',true],['query','back',true],['batch',1,ids]]});
  }
  assert.deepEqual(readdirSync(dir).sort(),names.sort());
}
for(const platform of ['android','ios'])inspect('react','vite',platform,true);
for(const framework of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
  for(const platform of platforms)inspect(framework,bundler,platform);
}
// 클릭을 연결한 직후, 첫 문서보다 onMount가 먼저 실행된 Android 기록이다.
function inspectMount(){
  const dir=join(root,'mount-before');
  const get=name=>JSON.parse(readFileSync(join(dir,name+'.json')));
  const build=get('build'),step=get('0');
  assert.deepEqual(readdirSync(dir).sort(),['0.json','0.png','build.json','order.json']);
  assert.equal(build.platform,'android');
  assert.equal(build.framework,'svelte');
  assert.equal(build.bundler,'vite');
  assert.deepEqual(build.inputs,sources('svelte').hashes);
  assert.deepEqual(build.runtime,{...recordedRuntime('svelte'),
    'packages/svelte/src/document.mjs':'c1b47d98b57505058f8ea275a2e0a855a9085cf9650ddecf324ba142202fe6c3'});
  const {app,...device}=build.device;
  assert.match(app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
  assert.ok(!apps.has(app));
  assert.deepEqual(device,devices.get('android'));
  assert.notEqual(build.files[0].sha256,files.get('svelte-vite')[0].sha256);
  assert.equal(digest(readFileSync(join(dir,'0.png'))),step.png);
  assert.ok(step.tree.some(r=>r.role==='android.view.SurfaceView'));
  assert.ok(!step.tree.some(r=>r.label));
  assert.deepEqual(get('order'),{sha256:build.files[0].sha256,
    status:"Cannot read properties of null (reading 'addEventListener')",
    steps:[['query','visit',false],['query','back',false]]});
}
inspectMount();
assert.equal(total,160);
assert.equal(new Set([...files.values()].map(list=>list[0].sha256)).size,13);
console.log('앱 링크와 버튼 · 수정 전 모바일 16단계, 웹 48단계와 수정 후 모바일 96단계');
