// 분리된 Chrome 문서에서 배분 높이와 이름이 지정된 조건을 검증한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {browser} from '../record-host.mjs';
import {containerMarkup} from './container-input.mjs';

const source=name=>readFileSync(new URL(name,import.meta.url),'utf8');
const markup='<!doctype html><style>'+source('containercolumn.css')+'</style>'+containerMarkup('containercolumn');
const variants=[
  ['column','','0px'],['column-reverse','','0px'],['column','','auto'],['column','148px','auto'],
];
const [mode,target]=process.argv.slice(2);
assert.equal(process.argv.length,4);
if(mode==='--verify')verify(JSON.parse(readFileSync(target,'utf8')));
else {
  assert.equal(mode,'--collect');
  await collect(target);
}

function verify({device,rows}){
  assert.match(device.version,/HeadlessChrome\/159\./);
  assert.equal(device.scale,1);
  const siblings=['40px','80px','none','216px','40.5px','40px'];
  const content=[176,136,224,0,175.5,176];
  assert.equal(rows.length,24);
  for(const [i,row] of rows.entries()){
    const [direction,height,flexBasis]=variants[Math.floor(i/6)];
    const n=i%6,h=content[n];
    const y=direction==='column-reverse'?16:240-h;
    assert.deepEqual(row,{direction,height,flexBasis,sibling:siblings[n],result:[
      [16,y,128,h+32],[32,y+16,24,h],[32,y+16+h,24,h/2],
      [32,y+16+1.5*h,8,220],[32,y+236+1.5*h,h>=160?72:35,12],
    ]});
  }
  console.log('Flex 열 크기와 위치 24장면 대조');
}

async function collect(target){
  const host=await browser(file=>file==='index.html'?markup:'');
  try{
    const device=await host.start();
    const rows=[];
    for(const [direction,height,flexBasis] of variants){
      for(const sibling of ['40px','80px','none','216px','40.5px','40px']){
        const result=host.evaluate('('+measure.toString()+')('+JSON.stringify({direction,height,flexBasis,sibling})+')');
        rows.push({direction,height,flexBasis,sibling,result});
      }
    }
    writeFileSync(target,JSON.stringify({device,rows},null,2)+'\n',{flag:'wx'});
    verify({device,rows});
  } finally {
    host.close();
  }
}

function measure({direction,height,flexBasis,sibling}){
  const el=id=>document.getElementById(id);
  el('box').style.flexDirection=direction;
  el('inner').style.height=height;
  el('inner').style.flexBasis=flexBasis;
  el('rail').style.display=sibling==='none'?'none':'block';
  el('rail').style.flexBasis=sibling==='none'?'40px':sibling;
  return ['inner','one','two','three','four'].map(id=>{
    const {x,y,width,height}=el(id).getBoundingClientRect();
    return [x,y,width,height];
  });
}
