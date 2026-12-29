// 같은 앱의 DOM과 브라우저 접근성 트리를 구분하고 모바일은 기기에서 읽은 역할과 이름을 비교한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../src/graph-files.mjs';
import {picture} from '../png/input.mjs';

assert.equal(process.argv.length,3);
const root=resolve(process.argv[2]);
const sources={
  'App.jsx':digest(readFileSync(new URL('App.jsx',import.meta.url))),
  'App.css':digest(readFileSync(new URL('App.css',import.meta.url))),
  'image.png':digest(picture(60,40,[27,78,168])),
  'spinon.json':digest(Buffer.from(JSON.stringify({schemaVersion:1,entry:'App.jsx',renderer:'document'}))),
};
const controls='crates/spinon-ffi/src/runtime_gpu/ffi/controls';
const runner='packages/cli/scripts/labelled-by/run.mjs';
const inputs=Object.fromEntries(['packages/renderer/src/document.mjs',controls+'.rs',controls+'/names.rs',
  controls+'/list.rs',controls+'/references.rs','packages/cli/scripts/record-host.mjs',runner]
  .map(key=>[key,digest(readFileSync(new URL('../../../../'+key,import.meta.url)))]));
// 이 기록에서는 읽기 전용 입력을 추가하기 전의 속성 검사와 컨트롤을 사용했다.
if(root===fileURLToPath(new URL('../../../../spec/internal/evidence/u08-labelled-by-2026-12-30',import.meta.url))){
  inputs['packages/renderer/src/document.mjs']='af8f5aaf9e42edbddefb130544a9eea133b22b866f84dd5c0338fa7ddedf5dd8';
  inputs['packages/cli/scripts/record-host.mjs']='444d28861f7a34eb860b7f1a5fc49efbd35cb555825484ed49dfd7044483893c';
  inputs[controls+'.rs']='69e11680750abd9982c51cf45fb93f4c84fefc94e7f4e6a4a62741b4a5d94073';
}
const initial={...inputs,
  [controls+'.rs']:'4d33f72fa54d0e2a0e68d0c6bc9298656b187a9bd73ce730bf08ea7d268b6fe3',
  [controls+'/list.rs']:'3acfc55add4580af3fd0578d7fb663708f52568f994a549d23fc22cf52c5ff34',
  [runner]:'3832bd16f5e5e3e1aad0d1809a2e5e3cdb69efbf9683d2f053081f52408b0b4b',
};
delete initial[controls+'/references.rs'];
const fallback=['확인','안내','도형','검색','목록','항목','다음'];
function names(i){
  if(i===2||i===3)return fallback;
  if(i===1)return ['신청 확인','신청 내역','신청','내역','내역',' 이름 찾기 ','다음'];
  return ['확인 예약','내역 예약','내역 내역',' 이름 찾기 ','예약','내역','다음'];
}
function browser(rows,status,i,tree){
  const notes=['내역','  이름   찾기  '];
  if(i!==2){notes.unshift(i===1?'신청':'예약');notes.push('나중');}
  assert.deepEqual(rows.map(r=>r.tag),['div','p','button','a','img','input','ul','li','button','div',...notes.map(()=>'span')]);
  assert.deepEqual(rows.slice(1,9).map(r=>r.label),[status,'확인','안내','도형','','목록','항목','다음']);
  assert.equal(rows[5].value,'');
  assert.equal(rows[4].image,60);
  assert.deepEqual(rows.slice(10).map(r=>r.label),notes);
  assert.ok(rows.slice(9).every(r=>r.frame.width===0&&r.frame.height===0));
  assert.ok(tree.includes('StaticText "'+status+'"'));
  const roles=Array.from(tree.matchAll(/^\s*- (button|link|image|textbox|list|listitem)\b(?: "([^"]*)")?/gm));
  assert.deepEqual(roles.map(m=>m[1]),['button','link','image','textbox','list','listitem','button']);
  assert.deepEqual(roles.map(m=>m[2]),names(i));
  return rows.slice(1,9);
}
function mobile(rows,status,expected,android){
  if(android){
    const layout='android.widget.FrameLayout';
    assert.deepEqual(rows.slice(0,5).map(r=>r.role),[layout,'android.widget.LinearLayout',layout,layout,'android.view.SurfaceView']);
    assert.ok(rows.slice(0,5).every(r=>r.label===''));
    rows=rows.slice(5);
    assert.deepEqual(rows.map(r=>r.role),['TextView','Button','TextView','ImageView','EditText','ListView','TextView','Button']
      .map(role=>'android.widget.'+role));
    assert.equal(rows[2].value,expected[1]);
  }else{
    assert.deepEqual(rows.map(r=>r.role),['AXApplication','AXStaticText','AXButton','AXLink','AXImage','AXTextField','AXGroup','AXButton']);
    assert.equal(rows[0].label,'스피논');
    const list=rows[6];
    assert.equal(list.roleDescription,'list');
    assert.equal(list.rowAtCenter.role,'AXStaticText');
    rows=[...rows.slice(1,7),list.rowAtCenter,rows[7]];
  }
  assert.equal(rows[4].value,'검색');
  assert.deepEqual(rows.map(r=>r.label),[status,...expected]);
  return rows;
}
// 첫 상태 문단이 보이지 않았던 별도 시도다. 정상 조합 수에 포함하지 않는다.
const launch=JSON.parse(readFileSync(join(root,'launch/run.json')));
assert.deepEqual([launch.platform,launch.bundler,launch.steps],['ios','vite',[[]]]);
assert.deepEqual(launch.sources,sources);
assert.deepEqual(launch.inputs,{...inputs,[runner]:'c85157b1948f84304256e487c2c1c8092b80dfe2c3c2cd3e8bb703e53abdfafe'});
assert.deepEqual(launch.frames,[{png:digest(readFileSync(join(root,'launch/0.png')))}]);
const devices=new Map();
for(const group of ['before','vite','rspack'])for(const platform of ['web','android','ios']){
  const before=group==='before',web=platform==='web',android=platform==='android';
  const read=name=>readFileSync(join(root,group,platform,name));
  const run=JSON.parse(read('run.json'));
  assert.equal(run.platform,platform);
  assert.equal(run.bundler,before?'vite':group);
  assert.deepEqual(run.sources,sources);
  assert.deepEqual(run.inputs,before?initial:inputs);
  assert.match(run.bundle,/^[a-f0-9]{64}$/);
  const {device,emptyAtLaunch,steps,frames}=run;
  if(before)assert.equal(emptyAtLaunch,undefined);
  else assert.ok(Number.isInteger(emptyAtLaunch)&&emptyAtLaunch>=0&&emptyAtLaunch<=(platform==='ios'?5:0));
  if(web)assert.match(device.version,/HeadlessChrome\/159\./);
  else assert.equal(device.version,android?'17':'iOS 26.2');
  if(android)assert.equal(device.sdk,'37');
  if(!devices.has(platform))devices.set(platform,device);
  assert.deepEqual(device,devices.get(platform));
  assert.equal(steps.length,7);
  assert.equal(frames.length,7);
  let geometry;
  for(const [i,rows] of steps.entries()){
    const status='단계 '+Math.min(4,i)+' 버튼 '+Number(i>=5)+' 링크 '+Number(i===6);
    const png=read(i+'.png');
    assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],device.viewport.map(n=>Math.round(n*device.scale)));
    const tree=web?read(i+'.png.txt'):null;
    assert.deepEqual(frames[i],{png:digest(png),...(web?{tree:digest(tree)}:{})});
    const expected=before?fallback:names(i);
    const controls=web?browser(rows,status,i,tree.toString()):mobile(rows,status,expected,android);
    for(const {enabled,frame:{x,y,width,height}} of controls){
      assert.ok(enabled&&[x,y,width,height].every(Number.isFinite)&&x>=0&&y>=0&&width>0&&height>0);
    }
    const positions=controls.map(r=>r.frame);
    geometry??=positions;
    assert.deepEqual(positions,geometry);
    assert.deepEqual(positions[5],positions[6]);
    for(const n of [1,2,3,4,5,7])assert.ok(positions[n].y>=positions[n-1].y+positions[n-1].height);
    if(web){
      assert.throws(()=>browser(rows,status,i,tree.toString().replace('button "'+names(i)[0]+'"','button "오류"')));
    }else{
      const altered=structuredClone(rows);
      altered[android?6:2].label='오류';
      assert.throws(()=>mobile(altered,status,expected,android));
    }
  }
  console.log(group,platform,'일곱 단계 확인',before&&!web?'참조 미반영 5단계':'이름 일치 7단계');
}
