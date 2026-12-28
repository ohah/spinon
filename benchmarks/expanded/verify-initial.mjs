import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {decodeRgbaPng} from '../../tools/css-reference/read-png-rgba.mjs';

// 두 플랫폼의 초기 누락을 정상 표본과 분리해 재검사한다.
const root=process.argv[2];
const log=readFileSync(join(root,'lynx-failure.log'),'utf8');
assert.match(log,/No BehaviorController defined for class image/);
for(const platform of ['android','ios']){
  const load=file=>readFileSync(join(root,platform,file));
  const data=JSON.parse(load('run.json'));
  assert.equal(data.platform,platform);
  assert.equal(data.variant,'lynx');
  assert.equal(data.steps.length,16);
  const ios=platform==='ios';
  if(!ios)assert.ok(log.includes('('+data.pid+')'));
  const top=ios?186:128,scale=ios?3:2.625;
  for(const [i,step] of data.steps.entries()){
    assert.equal(step.nodes.length,ios?10:2);
    const bytes=load(i+'.png');
    assert.equal(createHash('sha256').update(bytes).digest('hex'),step.png);
    const im=decodeRgbaPng(bytes);
    for(const [x,y] of [[12,12],[60,60],[108,108],[150,54],[180,174]]){
      assert.deepEqual(im.getPixel(Math.floor(x/4*scale),top+Math.floor((96+y/4)*scale)),[255,255,255,255]);
    }
  }
  console.log(platform,data.steps.length);
}
