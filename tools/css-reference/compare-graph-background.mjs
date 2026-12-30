import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const [chrome,render,runtime]=process.argv.slice(2);
const read=file=>readFileSync(file,'utf8');
const {rows:{reference,builds}}=JSON.parse(read(chrome));
assert.deepEqual(Object.keys(reference),['offset','repeat','scaled','cover','center','bottom','contain','layers','twice']);
assert.deepEqual(builds.map(b=>b.bundler),['vite','rspack']);
for (const build of builds) {
  assert.equal(build.matched,432);
  assert.deepEqual(build.mobile.map(m=>m.platform),['android','ios']);
  for (const {prior,candidate,changed,size} of build.mobile) {
    assert.equal(changed.length,1);
    assert.match(changed[0],/^spinon:\/\/\/images\/[a-f0-9]{64}\.png$/);
    assert.deepEqual(Object.keys(prior),Object.keys(candidate));
    assert.deepEqual(Object.keys(prior).filter(k=>prior[k]!==candidate[k]),changed);
    assert.equal(size.payloadBytes,80);
    assert.equal(size.oneByteBelow,'Size');
    assert.equal(size.wireBytes,size.metadataBytes+size.payloadBytes);
    assert.equal(size.targetBytes,size.reusedBytes+80);
  }
}
function load(file) {
  const log=read(file);
  assert.match(log,/test result: ok\. [1-9]\d* passed; 0 failed/);
  const pixels=new Map();
  for (const [,key,data] of log.matchAll(/((?:cpu|gpu|runtime)-[a-z]+) (\[\[.*\]\])/g)) {
    assert.ok(!pixels.has(key));
    pixels.set(key,JSON.parse(data));
  }
  return pixels;
}
const painted=load(render),document=load(runtime);
const result={};
function check(name,pixels,want,alpha=false) {
  assert.equal(pixels.length,48,name);
  assert.equal(want.length,48);
  let max=0;
  for (let i=0;i<48;i++) {
    assert.equal(pixels[i].length,alpha?4:3);
    if (alpha) assert.equal(pixels[i][3],255);
    for (let c=0;c<3;c++) {
      const error=Math.abs(pixels[i][c]-want[i][c]);
      assert.ok(error<=1,name+' '+i+' '+pixels[i]+' / '+want[i]);
      max=Math.max(error,max);
    }
  }
  result[name]=max;
}
for (const [name,want] of Object.entries(reference)) {
  check('cpu-'+name,painted.get('cpu-'+name),want);
  check('gpu-'+name,painted.get('gpu-'+name),want,true);
  check('runtime-'+name,document.get(name==='offset'?'cpu-div':'runtime-'+name),want);
}
for (const selector of ['body','html']) check('runtime-'+selector,document.get('cpu-'+selector),reference.offset);
console.log(JSON.stringify({pixelsPerCase:48,maxChannelError:result},null,2));
