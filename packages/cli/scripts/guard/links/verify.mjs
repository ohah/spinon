import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../../src/graph-files.mjs';
import {build,matrix} from './build.mjs';
import {buttonHash,withButtonCli} from './archive.mjs';

const [root]=process.argv.slice(2);
assert.ok(root);
const read=name=>JSON.parse(readFileSync(join(root,name)));
const repo=new URL('../../../../../',import.meta.url);
const dir='packages/cli/scripts/guard/links/';
const source='packages/platform/src/touch.mjs';
const names=[source,dir+'button-only.mjs.txt',dir+'build.mjs',dir+'capture.mjs','tools/css-reference/chromium-session.mjs'];
const sources=read('sources.json');
assert.deepEqual(sources,Object.fromEntries(names.map(name=>[name,digest(readFileSync(new URL(name,repo)))])));
assert.equal(sources[dir+'button-only.mjs.txt'],buttonHash);
assert.notEqual(sources[source],buttonHash);
const product='Chrome/159.0.8154.113';
const browserHash='e0c92936cb30387f11e6e008f8b488c32fdc806ca8b322ad3860b0c6eec2c468';

// 재지정된 클릭은 새 대상에서 관찰되지만 포인터 종료는 원래 잡은 요소에서 관찰된다.
function expected(mode,stage){
  const href={first:'#one',second:'#two',same:'#one'};
  let id=1,count=0;
  function tap(start,end,action,blocked){
    id++;
    const event=(name,target,canceled=false)=>[name,id,'touch',true,target,canceled];
    const events=[event('pointerdown',start)];
    const canceled=action==='cancel';
    const stop=mode==='default'&&blocked.includes(stage);
    if(canceled)events.push(event('pointercancel',start));
    else events.push(event('pointerup',start),event('click',end,stop));
    if(!canceled&&!stop)count++;
    const link=action==='remove'?null:action==='href'?'#changed':href[end]??null;
    return {
      before:[start,href[start]??null,true,true],
      after:[end,link,start===end,start===end&&action!=='child'],
      action,events,count,hash:canceled||stop?'':link??'',
    };
  }
  return [
    tap('button','button','tap',[]),tap('first','first','tap',[]),
    tap('button','second','tap',['after']),tap('first','second','tap',['after']),
    tap('first','same','tap',['after']),tap('text','second','tap',['after']),
    tap('first','button','tap',['before','after']),
    tap('first','first','href',['after']),tap('first','first','remove',['after']),
    tap('first','first','child',[]),tap('first','second','cancel',[]),
    tap('second','second','tap',[]),
  ];
}

const jobs=[];
for(const stage of ['before','after']){
  const files=[];
  for(const row of matrix){
    const name=[row.bundler,row.framework,row.mode].join('-')+'.json';
    files.push(name);
    const {rows,handler,product:version,browserHash:binary,...metadata}=read(join(stage,name));
    assert.equal(version,product);
    assert.equal(binary,browserHash);
    assert.deepEqual(rows,expected(row.mode,stage));
    assert.equal(handler,row.mode==='browser'?null:stage==='before'?buttonHash:sources[source]);
    jobs.push({stage,row,expectedBuild:{...metadata,handler}});
  }
  assert.deepEqual(readdirSync(join(root,stage)).sort(),files.sort());
}
assert.deepEqual(readdirSync(root).filter(s=>s!=='README.md').sort(),['after','before','sources.json']);
await withButtonCli(async old=>{
  for(const job of jobs){
    const actual=await build(job.row,null,job.stage==='before'?old:undefined);
    assert.deepEqual(job.expectedBuild,actual);
  }
});
console.log('웹 링크와 버튼 24개 빌드, Chrome 터치·취소 288단계와 이동 주소 일치');
