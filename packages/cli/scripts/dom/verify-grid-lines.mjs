// 고정된 두 열과 한 행에서 위치, 간격을 포함한 너비와 크기 조건을 독립 계산한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {browser} from '../record-host.mjs';
import {containerMarkup} from './container-input.mjs';

const cases=[
  ["2","1",48,192],
  ["auto/3","auto/2",48,192],
  ["2/span 1","1/span 1",48,192],
  ["span 1/3","span 1/2",48,192],
  ["1/span 2","1",0,240],
  ["span 2/3","1",0,240],
  ["-2","-2",48,192],
  ["-2/-1","-2/-1",48,192],
  ["-3/span 2","auto/-1",0,240],
  ["span 2/-1","span 1/-1",0,240],
  ["1/-1","-2/2",0,240],
  ["auto/-2","-2/span 1",0,8],
  ["-3","1",0,8],
  ["2/auto","1/auto",48,192],
];
const [mode,target]=process.argv.slice(2);
assert.equal(process.argv.length,4);
if(mode==='--collect'){
  const css=readFileSync(new URL('containerline.css',import.meta.url),'utf8');
  const page='<!doctype html><style>'+css+'</style>'+containerMarkup('containerline');
  const host=await browser(file=>file==='index.html'?page:'');
  try {
    const device=await host.start();
    const rows=cases.map(([column,row])=>host.evaluate(
      '('+measure.toString()+')('+JSON.stringify([column,row])+')'));
    writeFileSync(target,JSON.stringify({device,rows},null,2)+'\n',{flag:'wx'});
  } finally {
    host.close();
  }
} else assert.equal(mode,'--verify');
const {device,rows}=JSON.parse(readFileSync(target,'utf8'));
assert.match(device.version,/HeadlessChrome\/159\./);
assert.equal(device.scale,1);
assert.deepEqual(rows,cases.map(([column,row,x,width])=>({
  column,row,frames:[
    [16+x,16,width+32,208],[32+x,32,width/4,176],
    [32+x,208,width/4,88],[32+x,296,8,220],[32+x,516,width>=160?72:35,12],
  ],
})));
console.log('한쪽 선, 음수 선과 span의 Grid 영역 '+rows.length+'장면 대조');

function measure([column,row]){
  const el=id=>document.getElementById(id);
  const tile=el('inner').style;
  tile.cssText='';
  tile.gridColumn=column;
  tile.gridRow=row;
  if (!tile.gridColumn || !tile.gridRow) throw Error(column+' '+row);
  const frames=['inner','one','two','three','four'].map(id=>{
    const {x,y,width,height}=el(id).getBoundingClientRect();
    return [x,y,width,height];
  });
  return {column,row,frames};
}
