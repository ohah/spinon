// 이벤트 도중의 조회는 마지막 화면에서, 포커스의 독립적인 표시는 매 화면의 세 영역에서 확인한다.
import assert from 'node:assert/strict';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {checkScreens,inputEvidence} from '../editor-input/evidence.mjs';
import {sources} from './source.mjs';

const {read,build,capture,bundles,complete}=inputEvidence(sources,import.meta.url,'state');
const steps=['ready','first','same','edit','second','back','leave'];
const grey=[216,216,216,255],yellow=[255,255,0,255],a=[0,255,0,255],b=[0,255,255,255];
const dex=new Set();
function verify(framework,bundler,platform,before=false){
  const web=platform==='web',android=platform==='android';
  const key=(before?'before-':'')+[framework,bundler,platform].join('-');
  const editor=build(key,framework,bundler,platform);
  if(android)dex.add(editor);
  const {device,binary}=JSON.parse(read(key+'/build.json'));
  const scale=android?1:device.scale;
  for(const [i,step] of steps.entries()){
    const name=key+'/'+step,show=step==='leave';
    const who=['-','a','a','a','b','a','-'][i];
    const current=before?'-':who;
    const focus=show?(before?'------------':'AA--BB--AA--'):'-';
    const within=show?(before?'nnnnnnnnnnnn':'YYYYYYYYYYnn'):'-';
    const status=show?(before?'6 1 12':'6 1 0'):'-';
    const menu=platform==='ios'&&step==='same'?['Select','Select All','AutoFill']:[];
    const labels=['Focus','First','Second','Match '+focus,'Ring '+focus,'Within '+within,'State '+status,...menu];
    const row=capture(name,platform,labels,i>=3?'a7':'a',who==='a',[['b',who==='b']]);
    if(menu.length)assert.ok(row.tree.slice(-3).every(x=>x.role==='AXStaticText'));
    assert.equal(row.active,web?(who==='-'?'body':who):undefined,name);
    const image=decodeRgbaPng(read(name+'.png'));
    for(const [index,color] of [0,1,2].map(j=>current==='-'?grey:j===2?yellow:current==='a'?a:b).entries()){
      const {x,y,width,height}=row.tree.find(item=>item.label===labels[index+3]).frame;
      const unit=device.scale/scale;
      assert.ok(Math.abs(width-276*unit)<=1&&Math.abs(height-36*unit)<=1,name);
      // 글자가 없는 상자 오른쪽의 아홉 점을 비교한다. iOS 좌표는 포인트, Android는 픽셀이다.
      for(const dx of [252,259,266])for(const dy of [8,18,28]){
        const pixel=image.getPixel(Math.round(x*scale+dx*device.scale),Math.round(y*scale+dy*device.scale));
        assert.deepEqual(pixel,color,name+' 표시 영역 '+index);
      }
    }
  }
  return binary;
}

checkScreens(()=>{
  for(const framework of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
    for(const platform of ['web','android','ios'])verify(framework,bundler,platform);
  }
  for(const platform of ['android','ios']){
    const previous=verify('react','vite',platform,true);
    const current=JSON.parse(read('react-vite-'+platform+'/build.json'));
    assert.notEqual(previous,current.binary);
  }
  assert.equal(dex.size,1);
  assert.deepEqual(bundles.get('beforereact-vite'),bundles.get('app-react-vite'));
  const screens=complete(14,140);
  console.log('편집기 상태 선택자 · 앱 18개와 수정 전 2개, 화면 '+screens+'개, 배경색 '+screens*27+'점 대조');
});
