// 전송 키와 패키지 없이 보관된 화면·상태 전이와 복구 대상을 재검사한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../packages/cli/src/graph-files.mjs';

// 단계, 활성 그래프, 최고 순번, 시도 번호, 누적 실패 수
const stages=[
  ['builtin','A',0,1,0],['signed','B',1,2,0],['restart','B',1,3,0],
  ['forged','B',1,4,0],['replay','B',1,5,0],['throw','B',4,7,1],
  ['timeout','B',6,9,2],['pending','E',7,10,2],['recover','B',8,11,3],
  ['next','F',9,12,3],['corrupt','A'],
];
const stageNames=items=>items.flatMap(([name])=>name==='pending'?[name]:[name,name+'-tap']);
export const screenshots=stageNames(stages);

function checkGraphs(graphs,font){
  assert.deepEqual(Object.keys(graphs).sort(),[...'ABCDEF']);
  const ids=new Set(),manifests=new Set();
  for(const [key,graph] of Object.entries(graphs)){
    assert.match(graph.snapshotId,/^local:[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/);
    ids.add(graph.snapshotId);
    manifests.add(graph.manifest);
    assert.match(graph.manifest,/^[a-f0-9]{64}$/);
    assert.ok(Number.isSafeInteger(graph.chunks)&&graph.chunks>=2);
    if(key!=='A')assert.ok(Number.isSafeInteger(graph.wireBytes)&&graph.wireBytes>0);
    for(const file of ['app.js','app.css','theme.css','spacing.css']){
      assert.ok(Object.hasOwn(graph.objects,file));
    }
    const paths=Object.keys(graph.objects);
    const required=['app.css','spacing.css','theme.css'];
    if(font){
      assert.equal(graph.objects[font.id],'sha256:'+font.sha256);
      required.push(font.id);
    }
    assert.deepEqual(paths.filter(k=>!k.endsWith('.js')).sort(),required.sort());
    assert.equal(paths.length,graph.chunks+required.length);
    for(const value of Object.values(graph.objects))assert.match(value,/^sha256:[0-9a-f]{64}$/);
  }
  assert.equal(ids.size,6);
  assert.equal(manifests.size,6);
  const {objects,transfer}=graphs.F;
  const paths=Object.keys(objects).sort();
  assert.deepEqual(paths,Object.keys(graphs.B.objects).sort());
  const changed=paths.filter(file=>objects[file]!==graphs.B.objects[file]);
  assert.deepEqual(changed,['spacing.css']);
  assert.deepEqual(transfer,{changed,reused:new Set(Object.values(objects)).size-1,fetched:1});
}

function checkSize(data,limit){
  const {size,graphs}=data;
  assert.equal(size.limit,limit);
  assert.equal(size.removed,true);
  const {normal,raw,header}=size;
  for(const hash of [size.encodedDigest,size.rawDigest])assert.match(hash,/^[0-9a-f]{64}$/);
  assert.notEqual(size.encodedDigest,size.rawDigest);
  assert.equal(normal.snapshotId,graphs.B.snapshotId);
  assert.equal(normal.wireBytes,graphs.B.wireBytes);
  for(const [key,graph] of Object.entries(graphs))if(key!=='A')assert.ok(graph.wireBytes<=limit);
  const base=new Set(Object.values(graphs.A.objects));
  const ids=[...new Set(Object.values(graphs.B.objects))];
  const fetched=ids.filter(id=>!base.has(id)).length;
  assert.equal(normal.fetchedObjects,fetched);
  assert.equal(normal.reusedObjects,ids.length-fetched);
  assert.ok(Number.isSafeInteger(normal.gzipObjects)&&normal.gzipObjects>0&&normal.gzipObjects<=fetched);
  assert.ok(Number.isSafeInteger(normal.fetchedBytes)&&normal.fetchedBytes>0);
  assert.ok(Number.isSafeInteger(header)&&header>=76&&header+5*fetched<normal.wireBytes);
  assert.deepEqual(raw,{...normal,wireBytes:header+5*fetched+normal.fetchedBytes,gzipObjects:0});
  assert.ok(raw.wireBytes>limit);
}

export function checkUpdate(dir,bundler,platform,data,font,limit,storage=false){
  assert.equal(data.platform,platform);
  assert.equal(data.bundler,bundler);
  assert.ok(['android','ios'].includes(platform)&&['vite','rspack'].includes(bundler));
  assert.equal(data.device.version,platform==='ios'?'iOS 26.2':'17');
  assert.equal(data.device.scale,platform==='ios'?3:2.625);
  const {graphs,observations}=data;
  checkGraphs(graphs,font);
  // 한도에 막혀 내장 앱으로 다시 시작한 횟수만큼 이후 시도 번호가 이동한다.
  const sequence=stages.slice();
  const shift=storage?2:limit===undefined?0:1;
  if(storage){
    assert.equal(limit,undefined);
    assert.equal(data.size,undefined);
    sequence.splice(1,0,['empty','A',0,2,0],['damaged','A',0,3,0]);
  }else if(shift){
    checkSize(data,limit);
    sequence.splice(1,0,['over','A',0,2,0]);
  }
  assert.deepEqual(observations.map(row=>row.name),stageNames(sequence));
  const reports=['javascript','timeout','interrupted'].map((reason,i)=>({
    reason,snapshotId:graphs['CDE'[i]].snapshotId,fallback:graphs.B.snapshotId,
    highWater:4+2*i,attempt:6+2*i+shift,
  }));
  let index=0;
  for(const [step,key,highWater,originalAttempt,failures] of sequence){
    for(const tapped of step==='pending'?[false]:[false,true]){
      const row=observations[index++];
      const label=(key==='F'?'B':key)+(tapped?'+':'');
      assert.equal(row.expected,label);
      if(font)assert.deepEqual(row.rows.map(item=>item.label).filter(label=>/^X+$/.test(label)),
        [tapped?'XXXXXX':'XXXX']);
      assert.ok(row.rows.some(item=>item.label===label));
      const buttons=row.rows.filter(item=>item.label==='열기'&&item.role.endsWith('Button'));
      assert.equal(buttons.length,1);
      assert.equal(buttons[0].enabled,true);
      const x=buttons[0].frame.x/(platform==='ios'?1:data.device.scale);
      assert.ok(Math.abs(x-(key==='A'?28:key==='F'?36:44))<=1);
      const png=readFileSync(join(dir,row.name+'.png'));
      assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
      assert.equal(digest(png),row.png);
      if(step==='corrupt'){
        assert.equal(row.state,null);
      }else{
        const attempt=key==='A'?originalAttempt:originalAttempt+shift;
        const trial=!tapped&&['signed','pending','next'].includes(step);
        assert.deepEqual(row.state,{highWater,attempt,trial,starting:!tapped&&key!=='A',
          reports:reports.slice(0,failures)});
      }
    }
  }
  return {bundler,platform,observations:index,recoveries:reports.length,changed:graphs.F.transfer.changed};
}
