// 이전 단계의 DOM 조회와 현재 화면의 필수·편집 상태를 따로 대조한다.
import assert from 'node:assert/strict';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {checkScreens,inputEvidence} from '../editor-input/evidence.mjs';
import {sources} from '../editor-state/source.mjs';

const inputs=framework=>sources(framework,import.meta.url);
const {read,build,capture,complete}=inputEvidence(inputs,import.meta.url,'required');
const chrome=JSON.parse(read('chrome.json'));
assert.equal(chrome.compat,'CSS1Compat');
assert.match(chrome.userAgent,/HeadlessChrome\/159\./);
const states={
  supported:['010','101','010','101'],optional:['010','011','010','011'],
  other:['000','001','000','001']
};
const expected={namespaced:['010'],radioGroup:['101','010','010'],radioCleared:['010','010','010'],
  foreign:states.other};
for(const type of ['text','search','tel','url','email','password','date','month','week','time',
  'datetime-local','number','checkbox','radio','file','unknown',' hidden ','TeXt']){
  expected['type='+type]=states.supported;
}
for(const type of ['range','color','submit','image','reset','button','hidden','HIDDEN']){
  expected['type='+type]=states.optional;
}
for(const suffix of ['',' disabled',' readonly']){
  for(const tag of ['input','textarea','select'])expected[tag+suffix]=states.supported;
  expected['button'+suffix]=states.optional;
  for(const tag of ['div','datalist','form','meter','object','progress','output','optgroup','option','fieldset']){
    expected[tag+suffix]=states.other;
  }
}
assert.deepEqual(chrome.rows,expected);

const phases=['ready','needed','locked','disabled','restored','done'];
const previous=['-','010','101','101','101','010'];
const edit=[[0,153,255],[0,255,0],[255,255,0],[255,0,153],[0,153,255],[0,153,255]];
const dex=new Set(),binaries=new Set(),scripts={web:new Set(),android:new Set(),ios:new Set()};
function verify(framework,bundler,platform){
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
  for(const [index,phase] of phases.entries()){
    const name=key+'/'+phase;
    const required=index>=1&&index<=3;
    const labels=['Check','Code','Next','Rule','Edit','State '+index+' '+previous[index]];
    const row=capture(name,platform,labels,'7',false,[],phase!=='disabled');
    const button=row.tree.find(r=>r.label==='Next');
    assert.deepEqual([button.tag??button.role,button.enabled],[web?'button':android?'android.widget.Button':'AXButton',true],name);
    assert.deepEqual(row.matches,web?[required,required,!required,required]:undefined,name);
    const image=decodeRgbaPng(read(name+'.png'));
    const colors={Rule:required?[255,153,0]:[0,255,255],Edit:edit[index]};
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
  for(const framework of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
    for(const platform of ['web','android','ios'])verify(framework,bundler,platform);
  }
  assert.equal(dex.size,1);
  assert.equal(binaries.size,12);
  for(const set of Object.values(scripts))assert.equal(set.size,6);
  assert.deepEqual(scripts.android,scripts.ios);
  console.log('필수 입력 비교 72종, 앱 18개, 화면',complete(12,108),'개 확인');
});
