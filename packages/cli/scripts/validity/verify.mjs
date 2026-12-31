// 값이 없을 때의 유효성, 검사 대상 제외 및 invalid의 캡처와 취소를 구분한다.
import assert from 'node:assert/strict';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {checkScreens,inputEvidence} from '../editor-input/evidence.mjs';
import {sources} from '../editor-state/source.mjs';

const inputs=framework=>sources(framework,import.meta.url);
const {read,build,capture,complete}=inputEvidence(inputs,import.meta.url,'validity');

function reference(){
  const chrome=JSON.parse(read('chrome.json'));
  assert.equal(chrome.compat,'CSS1Compat');
  assert.match(chrome.userAgent,/HeadlessChrome\/159\./);
  const rows={};
  for(const [value,keys] of [
    ['10110101','empty optional'],
    ['11001011','detached missing line clear restored legend'],
    ['10110111','filled space zero emoji'],
    ['00100111','locked both disabled fieldset'],
    ['01000111','datalist'],
  ])for(const name of keys.split(' '))rows[name]=value;
  for(const type of ['TeXt','search','tel','password','unknown']){
    rows[type]=rows.missing;
    rows[type+' filled']=rows.filled;
  }
  assert.deepEqual(chrome.rows,rows);
  assert.deepEqual(chrome.events,[['parent',1,false],['field',2,false],['field',2,true]].map(
    ([who,phase,cancelled])=>[who,'invalid',true,phase,true,false,true,false,cancelled]));
  assert.deepEqual(chrome.results,[false,true]);
  assert.deepEqual(chrome.identity,['[object ValidityState]',true,'TypeError',true]);
  assert.deepEqual(chrome.descriptors,['willValidate','validity','checkValidity','valueMissing','valid'].map(
    key=>[key,true,true,false,key==='checkValidity'?key:'get '+key,0,'TypeError']));
  return chrome;
}

const phases=['ready','needed','typed','erased','locked','disabled','restored','optional','done'];
// 2와 3단계는 입력 처리 중의 현재 값, 나머지 단계는 버튼으로 바꾸기 직전의 상태를 읽는다.
const logs=['-','101101-','101101-','110010CT','110010CT','001001-','001001-','110010CT','101101-'];
const dex=new Set(),binaries=new Set(),scripts={web:new Set(),android:new Set(),ios:new Set()};

function verify(framework,bundler,platform,chrome){
  const key=[framework,bundler,platform].join('-');
  const web=platform==='web',android=platform==='android';
  const editor=build(key,framework,bundler,platform);
  if(android)dex.add(editor);
  const {device,binary,files}=JSON.parse(read(key+'/build.json'));
  if(!web)binaries.add(binary);
  scripts[platform].add(files[0].sha256);
  if(web)assert.equal(device.version,chrome.userAgent);
  const scale=android?1:device.scale;
  const photos=new Set();
  for(const [i,phase] of phases.entries()){
    const name=key+'/'+phase;
    const required=i>=1&&i<=6,locked=i===4,disabled=i===5,focused=i===2||i===3;
    const active=!locked&&!disabled;
    const value=i===2?'7':'';
    const missing=active&&required&&!value;
    const labels=['Check','Code','Next','Rule','Edit','State '+i+' '+logs[i]];
    const row=capture(name,platform,labels,value,focused,[],!disabled);
    const button=row.tree.find(r=>r.label==='Next');
    assert.deepEqual([button.tag??button.role,button.enabled],[web?'button':android?'android.widget.Button':'AXButton',true],name);
    assert.deepEqual(row.matches,web?[active,missing,!missing,active&&!missing,missing,required,disabled,locked,focused]:undefined,name);
    const image=decodeRgbaPng(read(name+'.png'));
    const colors={Rule:!active?[216,216,216]:missing?[255,51,102]:[0,204,153],
      Edit:locked?[255,255,0]:disabled?[255,0,153]:required?[255,153,0]:[0,153,255]};
    for(const [label,color] of Object.entries(colors)){
      const {x,y,width,height}=row.tree.find(r=>r.label===label).frame;
      const unit=device.scale/scale;
      assert.ok(Math.abs(width-276*unit)<=1&&Math.abs(height-32*unit)<=1,name);
      for(const dx of [252,259,266])for(const dy of [8,16,24]){
        const pixel=image.getPixel(Math.round(x*scale+dx*device.scale),Math.round(y*scale+dy*device.scale));
        assert.deepEqual(pixel,[...color,255],name+' 표시 영역 '+label);
      }
    }
    assert.ok(!photos.has(row.png),name+' 중복 화면');
    photos.add(row.png);
  }
}

checkScreens(()=>{
  const chrome=reference();
  for(const framework of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
    for(const platform of ['web','android','ios'])verify(framework,bundler,platform,chrome);
  }
  assert.equal(dex.size,1);
  assert.equal(binaries.size,12);
  for(const set of Object.values(scripts))assert.equal(set.size,6);
  assert.deepEqual(scripts.android,scripts.ios);
  console.log('유효성 비교 27종, 앱 18개, 화면',complete(12,162),'개 확인');
});
