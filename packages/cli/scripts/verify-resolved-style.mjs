import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';

const root=resolve(process.argv[2]);
const extended=process.argv[3]==='--extended';
assert.ok(extended || !process.argv[3] || process.argv[3]==='--before');
function keywords(first){
  const [t,r,b,l]=first?['solid','dashed','dotted','solid']:['dotted','solid','dotted','solid'];
  return {
    'border-style':first?'solid dashed dotted solid':'dotted solid',
    'border-top-style':t,'border-right-style':r,'border-bottom-style':b,'border-left-style':l,
    cursor:first?'pointer':'auto',isolation:first?'isolate':'auto',direction:'ltr','writing-mode':'horizontal-tb',
    'font-weight':first?'700':'400','font-style':first?'italic':'normal','line-break':'auto',
    'text-align':first?'center':'start','text-transform':first?'uppercase':'none',
    'text-overflow':first?'ellipsis':'clip','word-break':first?'break-all':'normal',
    'overflow-wrap':first?'anywhere':'normal','white-space-collapse':first?'preserve':'collapse',
    'text-wrap-mode':first?'nowrap':'wrap','text-decoration-style':first?'dashed':'solid',
    'flex-direction':first?'column':'row','flex-wrap':first?'wrap':'nowrap','object-fit':first?'contain':'cover',
  };
}
const inputs=[];
for(const bundler of ['vite','rspack']){
  const path=join(root,bundler);
  const read=name=>readFileSync(join(path,name));
  const before=read('before.css').toString(),after=read('after.css').toString();
  assert.match(before,/border-box; width: 240px; height: 80px/);
  assert.match(after,/content-box; width: 176px; height: 64px/);
  inputs.push([before,after]);
  for(const generation of [1,2]){
    const first=generation===1;
    const expected=first?{
      borderSize:[240,80],margin:[4,12,8,-4],border:[8,8,8,8],padding:[4,12,8,16],contentSize:[196,52],
    }:{
      borderSize:[200,88],margin:[8,16,8,16],border:[8,8,8,8],padding:[4,4,4,4],contentSize:[176,64],
    };
    const reference=JSON.parse(read('web-'+generation+'.json')).oracle;
    assert.equal(Object.keys(reference).length,extended?53:30);
    const original={...reference};
    if(extended){
      for(const [key,value] of Object.entries(keywords(first))){
        assert.equal(reference[key],value,key);
        delete original[key];
      }
      for(const file of ['before.css','after.css','App.jsx']){
        assert.deepEqual(readFileSync(join(root,'before',bundler,file)),read(file));
      }
    }
    assert.equal(reference.width,first?'240px':'176px');
    assert.equal(reference.height,first?'80px':'64px');
    assert.equal(reference.margin,first?'4px 12px 8px -4px':'8px 16px');
    assert.equal(reference.padding,first?'4px 12px 8px 16px':'4px');
    assert.equal(reference.color,'rgb(51, 85, 119)');
    assert.equal(reference['font-size'],first?'20px':'24px');
    for(const platform of ['web','android','ios']){
      const name=platform+'-'+generation;
      const row=JSON.parse(read(name+'.json'));
      assert.equal(row.platform,platform);
      assert.equal(row.bundler,bundler);
      assert.equal(row.generation,generation);
      assert.equal(row.stale,!first);
      assert.equal(row.node.tag,'p');
      assert.deepEqual(row.mcp,row.node);
      assert.deepEqual(row.node.boxModel,expected);
      assert.deepEqual(row.node.resolvedStyle,reference,name);
      assert.doesNotMatch(JSON.stringify(row.node),/target|missing|\.title|조사 대상|ruleMatch/);
      if(platform!=='web')assert.equal(row.oracle,null);
      if(extended){
        const earlier=JSON.parse(readFileSync(join(root,'before',bundler,name+'.json')));
        assert.equal(earlier.platform,platform);
        assert.equal(earlier.bundler,bundler);
        assert.equal(earlier.generation,generation);
        assert.equal(earlier.stale,!first);
        assert.deepEqual(earlier.node,earlier.mcp);
        assert.deepEqual(earlier.node.resolvedStyle,original);
        assert.deepEqual(earlier.node.boxModel,expected);
        assert.deepEqual(earlier.oracle,row.oracle);
        assert.doesNotMatch(JSON.stringify(row.node),/styleCodes/);
      }
      if(platform!=='web'&&process.argv[3]==='--before'){
        const earlier=JSON.parse(readFileSync(join(root,'before',bundler,name+'.json')));
        assert.equal(earlier.platform,platform);
        assert.equal(earlier.bundler,bundler);
        assert.equal(earlier.generation,generation);
        assert.deepEqual(earlier.node,earlier.mcp);
        assert.equal(earlier.node.computed.visibility,null);
        assert.equal(earlier.node.computed.zIndex,null);
        const expectedEarlier={...reference};
        delete expectedEarlier.visibility;
        delete expectedEarlier['z-index'];
        assert.deepEqual(earlier.node.resolvedStyle,expectedEarlier);
      }
      const png=read(name+'.png');
      assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
      assert.ok(png.readUInt32BE(16)>240&&png.readUInt32BE(20)>180);
    }
  }
}
assert.deepEqual(inputs[0],inputs[1]);
console.log('CLI와 MCP · 6개 앱 · 12개 장면의 CSS '+(extended?'30→53':'30')+'개와 사방 값 확인');
