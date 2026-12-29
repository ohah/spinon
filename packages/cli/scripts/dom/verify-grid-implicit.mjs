// 자동 배치에서 정한 영역과 같은 길이를 적고 선을 지정한 경우를 대조한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {browser} from '../record-host.mjs';
import {containerMarkup} from './container-input.mjs';

const cases=[
  ["grid-auto-flow:column;grid-auto-columns:40px 224px;grid-auto-rows:208px","auto","auto","40px 224px","208px",2,1,48,0,192,176],
  ["grid-template-columns:80px 184px;grid-auto-columns:120px;grid-auto-rows:168px","auto","auto","80px 184px","168px",2,1,88,0,152,136],
  ["grid-template-columns:40px 224px;grid-auto-rows:40px 208px","2","2","40px 224px","40px 208px",2,2,48,48,192,176],
  ["grid-template-columns:40px;grid-template-rows:208px;grid-auto-columns:224px","2/3","1","40px 224px","208px",2,1,48,0,192,176],
  ["grid-template-columns:40px 224px;grid-template-rows:208px;grid-auto-columns:88px 184px","-4/-3","1","184px 40px 224px","208px",1,1,0,0,152,176],
  ["grid-template-columns:40px 108px 108px;grid-auto-columns:20px;grid-auto-rows:208px","span 2","auto","40px 108px 108px","208px","2/4",1,48,0,192,176],
  ["grid-template-columns:224px;grid-auto-columns:30px;grid-auto-rows:40px 208px","auto","auto","224px","40px 208px",1,2,0,48,192,176],
  ["grid-template-columns:40px 224px;grid-template-rows:208px;grid-auto-rows:auto;grid-auto-columns:1fr","2","1","40px 224px","208px",2,1,48,0,192,176],
  ["grid-auto-flow:column;grid-auto-columns:40px 224px;grid-auto-rows:208px","auto","auto","40px 224px","208px",2,1,48,0,192,176],
];
const [mode,target]=process.argv.slice(2);
assert.equal(process.argv.length,4);
if(mode==='--collect'){
  const css=readFileSync(new URL('containerimplicit.css',import.meta.url),'utf8');
  const page='<!doctype html><style>'+css+'</style>'+containerMarkup('containerimplicit');
  const host=await browser(file=>file==='index.html'?page:'');
  try {
    const device=await host.start();
    const rows=cases.map(item=>host.evaluate(
      '('+measure.toString()+')('+JSON.stringify(item.slice(0,7))+')'));
    writeFileSync(target,JSON.stringify({device,rows},null,2)+'\n',{flag:'wx'});
  } finally {
    host.close();
  }
} else assert.equal(mode,'--verify');
const {device,rows}=JSON.parse(readFileSync(target,'utf8'));
assert.match(device.version,/HeadlessChrome\/159\./);
assert.equal(device.scale,1);
assert.deepEqual(rows,cases.map(item=>{
  const [x,y,w,h]=item.slice(7);
  const frames=[
    [16+x,16+y,w+32,h+32],[32+x,32+y,w/4,h],[32+x,32+y+h,w/4,h/2],
    [32+x,32+y+1.5*h,8,220],[32+x,252+y+1.5*h,w>=160&&h>=160?72:35,12],
  ];
  return {input:item.slice(0,7),implicit:frames,explicit:frames};
}));
console.log('암시 트랙과 직접 지정한 영역 '+rows.length+'장면 대조');

function measure(input){
  const [parent,column,row,cols,rows,explicitColumn,explicitRow]=input;
  const el=id=>document.getElementById(id);
  function frames(grid,c,r,rail) {
    const box=el('box').style;
    box.cssText='grid:none;'+grid;
    const tile=el('inner').style;
    tile.cssText='';
    tile.gridColumn=c;
    tile.gridRow=r;
    el('rail').style.gridColumn=rail;
    if (!tile.gridColumn || !tile.gridRow) throw Error(c+' '+r);
    return ['inner','one','two','three','four'].map(id=>{
      const {x,y,width,height}=el(id).getBoundingClientRect();
      return [x,y,width,height];
    });
  }
  const implicit=frames(parent,column,row,'1');
  const explicit=frames('grid-template-columns:'+cols+';grid-template-rows:'+rows,
    explicitColumn,explicitRow,column==='-4/-3'?'2':'1');
  return {input,implicit,explicit};
}
