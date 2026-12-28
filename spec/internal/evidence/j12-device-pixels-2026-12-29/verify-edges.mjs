import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

for (const scale of [1,2.625,3]) {
  const load=folder=>JSON.parse(readFileSync(new URL('./'+folder+'/chrome-'+scale+'.json',import.meta.url)));
  const content=load('content'), border=load('border');
  const round=x=>Math.round(x*scale);
  for (const data of [content,border]) {
    assert.match(data.version,/HeadlessChrome\/159\./);
    assert.equal(data.scale,scale);
    const initial=data===content;
    const offsets=initial?[-3,-1,0,1,2,3,4,8,13]:[-20,-16,-12,-8,-4,-2,0,1,2,3,4,5,6,7,8,9,10,12,16];
    let index=0, direct=0, shifted=0;
    for(const width of [0,10,15,31,47.5,52.25]) for(const left of offsets){
      const [x,y,w,h,a,b]=data.rows[index++];
      assert.deepEqual([x,y,w,h],initial?[left+11,12,width,31]:[left,left,width,width]);
      if(round(w)!==a||round(h)!==b) direct++;
      if(round(x+w)-round(x)!==a||round(y+h)-round(y)!==b) shifted++;
      const top=initial?3:left;
      assert.equal(round(left+w)-round(left),a);
      assert.equal(round(top+h)-round(top),b);
    }
    assert.equal(index,data.rows.length);
    assert.equal(direct,scale===2.625?(initial?13:21):0);
    assert.equal(shifted,scale===2.625&&initial?12:0);
    console.log(scale,initial?'내용 시작점':'테두리 시작점',index,direct,shifted);
  }
}
