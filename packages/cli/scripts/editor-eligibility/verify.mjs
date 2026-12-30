// 편집 중의 조회, 제어 값과 독립적인 OS 표시, 형제의 세 배경색을 함께 대조한다.
import assert from 'node:assert/strict';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {checkScreens,inputEvidence} from '../editor-input/evidence.mjs';
import {sources} from '../editor-state/source.mjs';

const input=framework=>sources(framework,import.meta.url);
const {read,build,capture,bundles,complete}=inputEvidence(input,import.meta.url,'eligibility');
const oracle=JSON.parse(read('chrome.json'));
const reference=[];
for(const [bits,keys] of [
  ['01010','default space date datetime-local time month week'],
  ['01110','empty hint text TEXT search tel password email url number invalid textarea fieldset0'],
  ['10110','readonly'],
  ['10101','both disabled fieldset1'],
  ['10010','color checkbox radio range submit hidden button file reset image button select editable2'],
  ['10000','div p editable5'],
  ['01000','editable0 editable1'],
  ['01010','editable3'],
  ['10001','editable4'],
]){
  for(const key of keys.split(' '))reference.push([key,...Array.from(bits,Number)]);
}
assert.deepEqual(oracle.rows.toSorted(),reference.toSorted());
const steps=['ready','edit','locked','disabled','both','absent','restored','done'];
const grey=[216,216,216,255],yellow=[255,255,0,255],green=[0,255,0,255],cyan=[0,255,255,255],orange=[255,153,0,255];
const dex=new Set();
function verify(framework,bundler,platform,before=false){
  const web=platform==='web',android=platform==='android';
  const key=(before?'before-':'')+[framework,bundler,platform].join('-');
  const editor=build(key,framework,bundler,platform);
  if(android)dex.add(editor);
  const {device,binary}=JSON.parse(read(key+'/build.json'));
  if(web)assert.deepEqual(device,oracle.device);
  const scale=android?1:device.scale;
  for(const [i,step] of steps.entries()){
    const name=key+'/'+step;
    const phase=[0,0,1,2,3,4,5,5][i];
    const enabled=i!==3&&i!==4,write=enabled&&i!==2;
    const hint=[0,2,3,6,7].includes(i);
    const log=step==='done'?(before?'-!!'.repeat(7):'W-W-RHRHR-W-WH'):'-';
    const labels=['Editor','Code','Next','Access','Hint','Use','State '+phase+' '+log];
    // 값이 없으면 두 모바일의 접근성 트리는 안내 문구를 편집기 값 자리에 표시한다.
    const value=i===1?'7':i===4?'B':!web&&hint?'Hint':'';
    const row=capture(name,platform,labels,value,i===1,[],enabled);
    const button=row.tree.find(r=>r.label==='Next');
    assert.deepEqual([button.tag??button.role,button.enabled],[web?'button':android?'android.widget.Button':'AXButton',true],name);
    assert.deepEqual(row.matches,web?[write,!write,hint,enabled,!enabled]:undefined,name);
    const image=decodeRgbaPng(read(name+'.png'));
    const colors=[before?grey:write?green:cyan,!before&&hint?yellow:grey,enabled?green:orange];
    for(const [index,color] of colors.entries()){
      const {x,y,width,height}=row.tree.find(item=>item.label===labels[index+3]).frame;
      const unit=device.scale/scale;
      assert.ok(Math.abs(width-276*unit)<=1&&Math.abs(height-32*unit)<=1,name);
      for(const dx of [252,259,266])for(const dy of [8,16,24]){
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
  const screens=complete(14,160);
  console.log('편집 가능 여부와 안내 문구 · 앱 18개와 수정 전 2개, 화면 '+screens+'개, 배경색 '+screens*27+'점 대조');
});
