import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {blankBrowser} from '../blank-browser.mjs';

export function measure(scale) {
  const css=readFileSync(new URL('App.css',import.meta.url),'utf8');
  const html='<!doctype html><style>'+css+'</style><div id="sample" class="wide"></div>';
  return blankBrowser('observe',scale,async evaluate=>{
    const mode=await evaluate('document.open();document.write('+JSON.stringify(html)+');document.close();document.compatMode');
    assert.equal(mode,'CSS1Compat');
    const query='new Promise(resolve=>{const boxes=[];const node=document.getElementById("sample");'+
      'const r=new ResizeObserver(([e])=>{const [b]=e.borderBoxSize;const c=e.contentRect;'+
      'boxes.push([b.inlineSize,b.blockSize,c.width,c.height,c.x,c.y]);'+
      'if(boxes.length===2){r.disconnect();resolve({version:navigator.userAgent,scale:devicePixelRatio,boxes});}'+
      'else requestAnimationFrame(()=>node.className="half");});r.observe(node);})';
    return evaluate(query);
  });
}

export function compare(reference,scale,label,step) {
  assert.match(reference.version,/HeadlessChrome\/159\./);
  assert.equal(reference.scale,scale);
  assert.equal(reference.boxes.length,2);
  const match=/R([\d.]+)x([\d.]+)/.exec(label);
  assert.equal(Boolean(match),[0,1,5].includes(step));
  if(!match) return 0;
  const [w,h,cw,ch,x,y]=reference.boxes[step===1?1:0];
  assert.deepEqual([w,h,x,y],[step===1?96:128,48,4,4]);
  const error=Math.max(Math.abs(cw-Number(match[1])),Math.abs(ch-Number(match[2])));
  assert.ok(error<=1/64,JSON.stringify({label,reference,error}));
  return error;
}
