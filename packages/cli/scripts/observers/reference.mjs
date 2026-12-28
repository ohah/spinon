import assert from 'node:assert/strict';
import {randomUUID} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';

export function measure(scale) {
  const {PATH,HOME,USER,TMPDIR}=process.env;
  const options={encoding:'utf8',env:{PATH,HOME,USER,TMPDIR},timeout:30000};
  const id='observe-'+randomUUID();
  const agent=(...args)=>execFileSync(process.env.AGENT_BROWSER_BIN||'agent-browser',['--session',id,...args],options);
  const css=readFileSync(new URL('App.css',import.meta.url),'utf8');
  const html='<!doctype html><style>'+css+'</style><div id="sample" class="wide"></div>';
  try {
    agent('--args','--force-device-scale-factor='+scale,'open','about:blank');
    const mode=agent('eval','document.open();document.write('+JSON.stringify(html)+');document.close();document.compatMode');
    assert.equal(JSON.parse(mode),'CSS1Compat');
    const query='new Promise(resolve=>{const boxes=[];const node=document.getElementById("sample");'+
      'const r=new ResizeObserver(([e])=>{const [b]=e.borderBoxSize;const c=e.contentRect;'+
      'boxes.push([b.inlineSize,b.blockSize,c.width,c.height,c.x,c.y]);'+
      'if(boxes.length===2){r.disconnect();resolve({version:navigator.userAgent,scale:devicePixelRatio,boxes});}'+
      'else requestAnimationFrame(()=>node.className="half");});r.observe(node);})';
    return JSON.parse(agent('eval',query));
  } finally {agent('close');}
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
