// 명시한 Grid의 선과 간격에서 예상 크기를 계산한 뒤 Chrome 원본을 비교한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {browser} from '../record-host.mjs';
import {containerMarkup} from './container-input.mjs';

const css=readFileSync(new URL('containergrid.css',import.meta.url),'utf8');
const markup='<!doctype html><style>'+css+'</style>'+containerMarkup('containergrid');
const inputs=[
  [40,224,208,false,false],[80,184,168,false,false],[40.5,223.5,207.5,false,false],
  [40,32,32,false,false],[40,224,208,true,false],[80,184,168,true,false],
  [40,224,208,false,true],[80,184,168,false,true],[40,224,208,false,false],
];
const alignments = [
  ['', '', [[224,208],[48,176]]],
  ['', 'justify-self:start', [[32,208],[0,176]]],
  ['', 'align-self:start', [[224,32],[48,0]]],
  ['', 'margin:auto', [[32,32],[0,0]]],
  ['align-items:start', '', [[224,32],[48,0]]],
  ['justify-items:center', '', [[32,208],[0,176]]],
  ['', 'margin:4px', [[216,200],[46,168]]],
  ['align-items:start', 'height:120px', [[224,120],[48,88]]],
];

function align([parent,child]){
  const get=id=>document.getElementById(id);
  get('box').style.cssText=parent;
  get('inner').style.cssText=child;
  const sizes=['inner','one'].map(id=>{
    const {width,height}=get(id).getBoundingClientRect();
    return [width,height];
  });
  return {child,parent,sizes};
}

function verifyAlignment({device,rows}){
  assert.match(device.version,/HeadlessChrome\/159\./);
  assert.equal(device.scale,1);
  assert.deepEqual(rows,alignments.map(([parent,child,sizes])=>({parent,child,sizes})));
  console.log('Grid의 정렬과 자동 여백 8장면 대조');
}

const [mode,target]=process.argv.slice(2);
assert.equal(process.argv.length,4);
const alignment = mode==='--verify-alignment' || mode==='--collect-alignment';
const check = alignment ? verifyAlignment : verify;
if(mode==='--verify' || mode==='--verify-alignment')check(JSON.parse(readFileSync(target,'utf8')));
else {
  assert.equal(mode,alignment?'--collect-alignment':'--collect');
  const page=alignment?markup.replace('@container tile (height: 0px) { #four { filter: blur(1px); } }',''):markup;
  const host=await browser(file=>file==='index.html'?page:'');
  try {
    const device=await host.start();
    const sample=(fn,input)=>host.evaluate('('+fn.toString()+')('+JSON.stringify(input)+')');
    const rows=alignment
      ? alignments.map(([parent,child])=>sample(align,[parent,child]))
      : inputs.map(input=>({input,result:sample(measure,input)}));
    writeFileSync(target,JSON.stringify({device,rows},null,2)+'\n',{flag:'wx'});
    check({device,rows});
  } finally {
    host.close();
  }
}

function verify({device,rows}){
  assert.match(device.version,/HeadlessChrome\/159\./);
  assert.equal(device.scale,1);
  assert.equal(rows.length,inputs.length);
  for(const [i,input] of inputs.entries()){
    const [a,b,row,span,fixed]=input;
    const x=16+(span?0:a+8);
    const w=(fixed?144:b+(span?a+8:0))-32;
    const h=(fixed?120:row)-32;
    assert.deepEqual(rows[i],{input,result:[
      [x,16,w+32,h+32],[x+16,32,w/4,h],[x+16,32+h,w/4,h/2],
      [x+16,32+1.5*h,8,220],[x+16,252+1.5*h,w>=160&&h>=160?72:35,12],
    ]});
  }
  console.log('Grid의 열과 행, 여러 열을 차지하는 항목, 자체 크기와 복원 9장면 대조');
}

function measure([a,b,row,span,fixed]){
  const el=id=>document.getElementById(id);
  el('box').style.gridTemplateColumns=a+'px '+b+'px';
  el('box').style.gridTemplateRows=row+'px';
  const tile=el('inner').style;
  tile.gridColumn=span?'1 / 3':'2 / 3';
  tile.width=fixed?'144px':'auto';
  tile.height=fixed?'120px':'auto';
  return ['inner','one','two','three','four'].map(id=>{
    const {x,y,width,height}=el(id).getBoundingClientRect();
    return [x,y,width,height];
  });
}
