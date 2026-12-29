import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

export const before="body { margin: 0; }\n.panel { padding: 28px; }\np { margin: 0; line-height: 48px; }\n.title { color: #112233; }\np:nth-child(2n) { color: #115588; }\np:nth-last-child(odd) { color: #334455; }\np:nth-of-type(2) { color: #225511; }\np:nth-last-of-type(-n + 1) { color: #007799; }\np:first-of-type { color: #662244; }\np:last-of-type { font-size: 23px; }\np:only-of-type { font-size: 26px; }\np:where(:nth-child(even)) { font-size: 18px; }\np:not(:nth-of-type(2n + 1)) { font-size: 28px; }\np:nth-last-child(2) { font-size: 31px !important; }\np:nth-child(+2n - 2) { font-size: 22px; }\n";
export const after=before.replace('child(2n)','child(2n + 1)').replace('(-n + 1)','(-n + 0)').replace(' !important','');

// 각 줄의 일치 여부는 앱과 별개의 Chrome 문서에서 확인한 두 결과를 따른다.
export function verify({platform,bundler,generation,node,mcp,oracle,stale}){
  assert.ok(['vite','rspack'].includes(bundler)&&['web','ios','android'].includes(platform));
  const first=generation===1;
  assert.ok(first||generation===2);
  assert.equal(stale,!first);
  assert.deepEqual(mcp,node);
  const color=first?[0,119,153,255]:[34,85,17,255],font=first?31:22;
  const matched=first?[3,4,5,7,8,10,12,13,14,15]:[3,4,7,10,12,13,14,15];
  assert.equal(node.tag,'p');
  assert.deepEqual(node.location,{file:'App.jsx',line:4,column:5});
  assert.equal(node.computed.fontSize,font);
  assert.deepEqual(node.computed.color.map(x=>Math.round(x*255)),color);
  assert.deepEqual(oracle,platform==='web'?
    {matched,color:'rgb('+color.slice(0,3).join(', ')+')',fontSize:font+'px'}:null);
  const result=first?
    ['specificity','order','unmatched','order','winner','unmatched','importance','unmatched','importance','importance','winner','importance']:
    ['specificity','unmatched','unmatched','winner','unmatched','unmatched','order','unmatched','specificity','order','order','winner'];
  assert.deepEqual(node.declarations?.map(r=>[r.line,r.property,r.reason??r.status]),
    result.map((status,i)=>[i+4,i<6?'color':'font-size',status]));
  assert.doesNotMatch(JSON.stringify(node),/target|missing|\.title|nth-|ruleMatch|조사 대상|#007799/);
}

if(import.meta.main){
  const root=process.argv[2];
  for(const bundler of ['vite','rspack']){
    const read=file=>readFileSync(join(root,bundler,file));
    assert.equal(read('before.css').toString(),before);
    assert.equal(read('after.css').toString(),after);
    for(const platform of ['web','android','ios'])for(const generation of [1,2]){
      const file=platform+'-'+generation;
      const record=JSON.parse(read(file+'.json'));
      assert.deepEqual([record.platform,record.bundler,record.generation],[platform,bundler,generation]);
      verify(record);
      assert.equal(read(file+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    }
  }
  console.log('형제 순서와 종류, 앱 6개, CLI와 MCP 장면 12개, 선언 144건 확인');
}
