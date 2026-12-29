// 반복 횟수가 정해진 목록과 길이를 직접 나열한 목록을 같은 표준 모드에서 비교한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {browser} from '../record-host.mjs';
import {containerMarkup} from './container-input.mjs';

const cases=[
  ["40px repeat(2,108px)","repeat(2,100px)","2/-1","1/-1","40px 108px 108px","100px 100px",48,192,176],
  ["80px repeat(2,88px)","repeat(2,80px)","-3/span 2","span 2/-1","80px 88px 88px","80px 80px",88,152,136],
  ["repeat(2,40px 84px)","repeat(2,100px)","-3/-1","1/span 2","40px 84px 40px 84px","100px 100px",140,100,176],
  ["repeat(2,40px) 84px repeat(2,38px)","repeat(2,80px)","3/-1","1/-1","40px 40px 84px 38px 38px","80px 80px",96,144,136],
  ["40px repeat(2,108px)","repeat(2,100px)","2/-1","1/-1","40px 108px 108px","100px 100px",48,192,176],
];
const [mode,target]=process.argv.slice(2);
assert.equal(process.argv.length,4);
if(mode==='--collect'){
  const css=readFileSync(new URL('containerrepeat.css',import.meta.url),'utf8');
  const page='<!doctype html><style>'+css+'</style>'+containerMarkup('containerrepeat');
  const host=await browser(file=>file==='index.html'?page:'');
  try {
    const device=await host.start();
    const rows=cases.map(item=>host.evaluate(
      '('+measure.toString()+')('+JSON.stringify(item.slice(0,6))+')'));
    writeFileSync(target,JSON.stringify({device,rows},null,2)+'\n',{flag:'wx'});
  } finally {
    host.close();
  }
} else assert.equal(mode,'--verify');
const {device,rows}=JSON.parse(readFileSync(target,'utf8'));
assert.match(device.version,/HeadlessChrome\/159\./);
assert.equal(device.scale,1);
assert.deepEqual(rows,cases.map(item=>{
  const [, , , , , ,x,w,h]=item;
  const frames=[
    [16+x,16,w+32,h+32],[32+x,32,w/4,h],[32+x,32+h,w/4,h/2],
    [32+x,32+1.5*h,8,220],[32+x,252+1.5*h,w>=160&&h>=160?72:35,12],
  ];
  return {input:item.slice(0,6),repeated:frames,flat:frames};
}));
console.log('고정 반복과 직접 나열한 목록 '+rows.length+'장면 대조');

function measure(input){
  const [columns,rows,column,row,flatColumns,flatRows]=input;
  const el=id=>document.getElementById(id);
  const tile=el('inner').style;
  tile.cssText='';
  tile.gridColumn=column;
  tile.gridRow=row;
  if (!tile.gridColumn || !tile.gridRow) throw Error(column+' '+row);
  function frames(a,b) {
    const box=el('box').style;
    box.cssText='';
    box.gridTemplateColumns=a;
    box.gridTemplateRows=b;
    if (!box.gridTemplateColumns || !box.gridTemplateRows) throw Error(a+' '+b);
    return ['inner','one','two','three','four'].map(id=>{
      const {x,y,width,height}=el(id).getBoundingClientRect();
      return [x,y,width,height];
    });
  }
  return {input,repeated:frames(columns,rows),flat:frames(flatColumns,flatRows)};
}
