// 탭을 처리할 때의 조회, 이후 너비 이력과 복원된 화면을 서로 다른 경로로 검사한다.
import assert from 'node:assert/strict';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {checkScreens,inputEvidence} from '../editor-input/evidence.mjs';
import {sources} from '../editor-state/source.mjs';

const input=framework=>sources(framework,import.meta.url);
const {read,build,screen,bundles,complete}=inputEvidence(input,import.meta.url,'tap');
const browserHash='e0c92936cb30387f11e6e008f8b488c32fdc806ca8b322ad3860b0c6eec2c468';
const path=['html','body','box','b','child'],disabled=['html','body','box','c'];
const sample=JSON.parse(read('time.json'));
for(const [key,n] of [['time',72],['variants',96],['mouse',27]]){
  const {product,html,rows,browserHash:hash}=JSON.parse(read(key+'.json'));
  assert.deepEqual([product,hash,html,rows.length],['Chrome/159.0.8154.113',browserHash,sample.html,n]);
  const mouse=key==='mouse';
  const clicks=[];
  for(const [i,[label,ms,active,color,events]] of rows.entries()){
    let expected=[];
    if(mouse){
      if(label==='press'||label==='press2')expected=path;
      if(label==='disabled')expected=disabled;
    }else{
      assert.ok(Math.abs(ms-[0,60,110,160,240,400][i%6])<30);
      if(i%6<3){
        if(label==='up'||label.endsWith('Up'))expected=path;
        if(label==='disabled up')expected=disabled;
      }
    }
    assert.deepEqual(active,expected);
    assert.equal(color,expected===path?'rgb(0, 255, 0)':expected===disabled?'rgb(255, 255, 0)':'rgba(0, 0, 0, 0)');
    for(const [kind,trusted,target,current] of events){
      assert.equal(trusted,label!=='js');
      if(kind==='click')clicks.push([label,target]);
      const match=mouse?expected:['mousedown','mouseup','click'].includes(kind)?path:[];
      assert.deepEqual(current,match);
    }
  }
  const labels=mouse?['release','js','release2']:key==='time'?['up']:
    ['scroll','short','none','shortNone'].flatMap(s=>[s+'1Up',s+'2Up']);
  assert.deepEqual(clicks,labels.map(name=>[name,name==='js'?'b':'child']));
}
const steps=['ready','first','second','off','drag','again'];
const dex=new Set(),frames=[];
function events(index,step){
  if(!index)return [];
  const id='ABC'[index-1];
  const result=[['pointerdown',true,'touch',id,'']];
  result.push([step==='drag'?'pointercancel':'pointerup',true,'touch',id,'']);
  if(step!=='drag'&&index!==3)result.push(['click',true,'touch',id,id]);
  return result;
}
function verify(framework,bundler,platform,before=false){
  const web=platform==='web',android=platform==='android';
  const key=(before?'before-':'')+[framework,bundler,platform].join('-');
  const editor=build(key,framework,bundler,platform);
  if(android)dex.add(editor);
  const {device,binary}=JSON.parse(read(key+'/build.json'));
  if(web)assert.deepEqual(device,{
    version:'Chrome/159.0.8154.113',
    hash:browserHash,
    scale:1,viewport:[402,874],
  });
  const px=android?1:device.scale;
  const unit=device.scale/px;
  const button=web?'button':android?'android.widget.Button':'AXButton';
  const text=web?'p':android?'android.widget.TextView':'AXStaticText';
  let previous;
  for(const [i,step] of steps.entries()){
    const name=key+'/'+step;
    const row=screen(name,platform);
    const phase=[0,1,2,2,2,3][i];
    // 비활성 탭과 드래그는 처리기를 부르지 않는다. 그 구간의 관찰 이력은 마지막 탭에서 읽는다.
    const labels=before?['Ready','A - - - -','AB -- -- - -','ABA --- --- - -']:
      ['Ready','A A - A -A-','AB AB -- A -A-B-','ABA ABA --- A -A-B-C-A-'];
    assert.deepEqual(row.tree.map(c=>c.label),['Tap','First','Second','Off','Lamp',labels[phase]],name);
    assert.deepEqual(row.tree.map(c=>c.tag??c.role),[text,button,button,button,text,text],name);
    assert.deepEqual(row.tree.map(c=>c.enabled),[true,true,true,false,true,true],name);
    const index=[0,1,2,3,1,1][i];
    if(index){
      const {x,y,width,height}=previous[index].frame;
      assert.deepEqual(row.point,[Math.round(x+width/2),Math.round(y+height/2)],name);
    }else assert.equal(row.point,null);
    assert.deepEqual(row.events,web?events(index,step):undefined,name);
    for(const [j,{frame}] of row.tree.entries()){
      const {x,y,width,height}=frame;
      const w=[null,240,240,240,64,null][j],h=[32,64,64,64,32,32][j];
      if(w)assert.ok(Math.abs(width-w*unit)<=1,name);
      assert.ok(Math.abs(height-h*unit)<=1&&Math.abs(x-24*unit)<=1,name);
      assert.ok(Math.abs(y-row.tree[0].frame.y-[0,32,108,184,260,292][j]*unit)<=1,name);
      assert.ok(width>0&&y>=0&&(x+width)*px<=device.viewport[0]*device.scale+1&&
        (y+height)*px<=device.viewport[1]*device.scale+1,name);
      if(previous)assert.deepEqual(frame,previous[j].frame,name);
    }
    const {x,y}=row.tree[4].frame;
    frames.push({name,bytes:read(name+'.png'),x,y,px,scale:device.scale});
    previous=row.tree;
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
  // 입력과 경로가 모두 맞은 뒤에만 화면을 하나씩 풀어 각 지점의 색을 확인한다.
  for(const {name,bytes,x,y,px,scale} of frames){
    const image=decodeRgbaPng(bytes);
    for(const dx of [52,58,70,100,140,190])for(const dy of [6,16,26]){
      const pixel=image.getPixel(Math.round(x*px+dx*scale),Math.round(y*px+dy*scale));
      assert.deepEqual(pixel,dx<64?[216,216,216,255]:[243,246,251,255],name+' 표시 복원');
    }
  }
  const screens=complete(14,120);
  console.log('탭의 활성 표시 · 앱 18개와 수정 전 2개, 화면 '+screens+'개, 배경색 '+screens*18+'점 대조');
});
