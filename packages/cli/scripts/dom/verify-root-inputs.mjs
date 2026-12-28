import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {runInNewContext} from 'node:vm';
import {readFacade} from '../../../../examples/bootstrap/read-facade.ts';

const path=resolve(process.argv[2]);
process.chdir(fileURLToPath(new URL('../../../../examples/bootstrap/',import.meta.url)));
const source=readFacade();
const rectangle=r=>[r.x,r.y,r.width,r.height];
for(const scale of [1,2.625,3]){
  const {version,scale:dpr,rows,special}=JSON.parse(readFileSync(join(path,'chrome-'+scale+'.json')));
  assert.equal(scale,dpr);
  assert.match(version,/HeadlessChrome\/159\./);
  assert.equal(special.length,5);
  let scene;
  const wrappers=new Map();
  const context={queueMicrotask,spinon:{__internal:{
    getNodeWrapper(id){return wrappers.get(id);},
    registerNodeWrapper(id,node){wrappers.set(id,node);return true;},
    unregisterNodeWrapper(){return true;},
    readDocument(kind,id,index){
      if(kind===4&&index===0&&id<3)return {exists:true,value:id+1};
      if(kind===1&&id>0&&id<4)return {value:1,text:'DIV'};
      if(kind===2&&id>0&&id<4)return {exists:true,value:id-1};
      if(kind===10)return {exists:true,text:JSON.stringify({...scene[id-1],scale,stamp:'장면'})};
      throw Error('예상하지 않은 조회');
    },
  }}};
  const install=runInNewContext(source,context);
  const jobs=[];
  const frame=install.observers(()=>{},fn=>jobs.push(fn));
  const root=context.document.documentElement;
  const inner=root.firstChild,child=inner.firstChild;
  const cases=new Set();
  for(const [mode,mid,margin,inputs,pairs] of rows){
    const label=JSON.stringify([mode,mid,margin]);
    assert.ok(['visible','hidden','clip','auto'].includes(mode));
    assert.ok(['visible','hidden'].includes(mid));
    assert.ok(['0px','8px','-4px','25%','10%','-100px'].includes(margin));
    assert.equal(inputs[0]['overflow-x'],mode);
    assert.equal(inputs[1]['overflow-y'],mid);
    assert.equal(pairs.length,2);
    cases.add(label);
    scene=inputs;
    let entries;
    const observer=new context.IntersectionObserver(e=>{entries=e;},{root,rootMargin:margin});
    observer.observe(child);
    observer.observe(inner);
    frame(cases.size);
    assert.equal(jobs.length,1);
    jobs.shift()();
    observer.disconnect();
    assert.equal(entries.length,2);
    for(const [n,target] of [child,inner].entries()){
      const entry=entries[n];
      const [id,bounds,rect,clip,visible,ratio]=pairs[n];
      assert.equal(id,n===0?'child':'inner');
      assert.equal(entry.target,target);
      assert.equal(entry.isIntersecting,visible);
      const actual=[...rectangle(entry.rootBounds),...rectangle(entry.boundingClientRect),
        ...rectangle(entry.intersectionRect),entry.intersectionRatio];
      [...bounds,...rect,...clip,ratio].forEach((expected,i)=>{
        assert.ok(Math.abs(actual[i]-expected)<=0.00001,
          [scale,label,id,i,actual[i],expected].join(' '));
      });
    }
  }
  assert.equal(rows.length,48);
  assert.equal(cases.size,48);
  console.log(scale,'배율에서 루트와 조상 창',cases.size,'조합, 대상 2개씩 확인');
}
