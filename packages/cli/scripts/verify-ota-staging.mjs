// 새 실행에서만 설치물과 묶음을 연다. 저장소 검사에서는 화면·매니페스트와 저장 전후 기록을 대조한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {checkUpdate} from '../../../tools/ci/update-result.mjs';
import {digest} from '../src/graph-files.mjs';
import {readPolicy} from '../src/ota-preview.mjs';

const [dir,mode,local,...extra]=process.argv.slice(2);
assert.ok(dir&&(!mode||(mode==='--record'&&local))&&!extra.length);
const hex=/^[0-9a-f]{64}$/;
const read=(path,name)=>readFileSync(join(path,name));
const save=(path,name,content)=>writeFileSync(join(path,name),content,{flag:'wx'});

function record(path,source,platform,bundler){
  const policy=readPolicy(join(source,'policy.json'),platform,'dev.spinon.notes','runtime:0.1.0',
    {'max-wire-bytes':'327680','max-staging-bytes':'655360'});
  const literal=Buffer.from(policy+'\0');
  const binary=platform==='ios'?read(source,'A/Spinon.app/Spinon'):
    execFileSync('unzip',['-p',join(source,'A/Spinon.apk'),'lib/arm64-v8a/libcounter.so'],
      {maxBuffer:128*1024*1024});
  assert.ok(binary.indexOf(literal)>=0&&binary.indexOf(literal)===binary.lastIndexOf(literal));
  const raw=read(source,'result.json'),data=JSON.parse(raw);
  checkUpdate(source,bundler,platform,data,undefined,undefined,true);
  assert.equal(data.device.app,JSON.parse(read(source,'A/preview.json')).id);
  const packet=read(source,'B.spu');
  assert.equal(digest(packet),data.storage.packet);
  assert.equal(packet.length,data.graphs.B.wireBytes);
  const manifest=read(source,'B/manifest.json');
  const object=JSON.parse(manifest).objects.filter(o=>o.sizeBytes>655360);
  assert.equal(object.length,1);
  assert.match(object[0].id,/^sha256:[0-9a-f]{64}$/);
  const bytes=read(source,'B/objects/'+object[0].id.slice(7));
  assert.equal(digest(bytes),data.storage.hash);
  bytes[0]^=1;
  assert.equal(digest(bytes),data.storage.damaged);
  const build={platform,bundler,app:data.device.app,binary:digest(binary),policy:digest(literal),
    packet:digest(packet),result:digest(raw)};
  mkdirSync(path);
  save(path,'result.json',raw);
  save(path,'build.json',JSON.stringify(build,null,2)+'\n');
  save(path,'B-manifest.json',manifest);
  for(const row of data.observations)save(path,row.name+'.png',read(source,row.name+'.png'));
}

function verify(path,bundler,platform,data,build){
  const result=checkUpdate(path,bundler,platform,data,undefined,undefined,true);
  assert.equal(result.observations,25);
  assert.equal(build.app,data.device.app);
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  const {storage:s,graphs:{A,B}}=data;
  for(const hash of [build.binary,build.policy,build.packet,s.hash,s.damaged])assert.match(hash,hex);
  assert.equal(s.packet,build.packet);
  assert.equal(s.wire,327680);
  assert.equal(s.staging,655360);
  assert.notEqual(s.hash,s.damaged);
  const body=read(path,'B-manifest.json'),manifest=JSON.parse(body);
  assert.equal(digest(body),B.manifest);
  assert.equal(manifest.snapshotId,B.snapshotId);
  assert.equal(manifest.target.platform,platform);
  assert.deepEqual(Object.fromEntries(manifest.resources.map(r=>[r.id,r.objectId])),B.objects);
  const old=new Set(Object.values(A.objects));
  const fetched=manifest.objects.filter(o=>!old.has(o.id));
  const sum=items=>items.reduce((n,o)=>n+o.sizeBytes,0);
  assert.deepEqual(fetched.filter(o=>o.sizeBytes>s.staging),[{id:'sha256:'+s.hash,sizeBytes:s.bytes}]);
  assert.ok(B.wireBytes<=s.wire&&s.wire<s.staging&&s.staging<s.bytes);
  assert.deepEqual(s.report,{snapshotId:B.snapshotId,wireBytes:B.wireBytes,gzipObjects:2,
    fetchedBytes:sum(fetched),fetchedObjects:fetched.length,reusedObjects:manifest.objects.length-fetched.length});
  // 내장 그래프의 객체도 디스크에 아직 없으면 새 파일이다. 전송에서 재사용한 개수로 빼지 않는다.
  const remainder=sum(manifest.objects)-s.bytes+body.length;
  assert.ok(remainder>0&&remainder<s.staging);
  const input={hash:s.packet,bytes:B.wireBytes};
  const none={objects:{},graphs:{}};
  const seed=hash=>({objects:{[s.hash]:{bytes:s.bytes,hash}},graphs:{}});
  const graphs={[B.manifest]:{hash:B.manifest,bytes:body.length}};
  const objects=Object.fromEntries(manifest.objects.map(o=>{
    const hash=o.id.slice(7);
    return [hash,{hash,bytes:o.sizeBytes}];
  }));
  assert.deepEqual(s.attempts,[
    {step:'empty',input,removed:true,before:none,after:none},
    {step:'damaged',input,removed:true,before:seed(s.damaged),after:seed(s.damaged)},
    {step:'signed',input,removed:true,before:seed(s.hash),after:{graphs,objects}},
  ]);
  return remainder;
}

const binaries=new Set();
for(const bundler of ['vite','rspack']){
  if(mode)mkdirSync(join(dir,bundler));
  for(const platform of ['android','ios']){
    const path=join(dir,bundler,platform);
    if(mode)record(path,join(local,bundler,platform),platform,bundler);
    const raw=read(path,'result.json'),data=JSON.parse(raw),build=JSON.parse(read(path,'build.json'));
    assert.equal(build.result,digest(raw));
    binaries.add(build.binary);
    const check=value=>verify(path,bundler,platform,value,build);
    const remainder=check(data);
    // 선행 지문 검사와 별도로 관찰 의미를 검사한다.
    const controls=[
      d=>d.storage.staging++,
      d=>d.storage.wire--,
      d=>d.storage.bytes--,
      d=>d.storage.damaged=d.storage.hash,
      d=>d.storage.report.fetchedBytes++,
      d=>d.storage.report.reusedObjects++,
      d=>d.storage.attempts.splice(0,1),
      d=>d.storage.attempts[0].input.hash=d.storage.damaged,
      d=>d.storage.attempts[1].input.bytes++,
      d=>d.storage.attempts[0].after.graphs=d.storage.attempts[2].after.graphs,
      d=>d.storage.attempts[1].removed=false,
      d=>d.storage.attempts[1].after=d.storage.attempts[2].before,
      d=>d.storage.attempts[2].before=d.storage.attempts[1].before,
      d=>delete d.storage.attempts[2].after.objects[d.storage.hash],
      d=>d.storage.attempts[2].after.graphs[d.graphs.B.manifest].bytes--,
      d=>d.observations[2].state.highWater++,
      d=>d.observations[4].state.trial=true,
      d=>d.observations[5].state.reports.push({}),
      d=>d.observations[6].state.starting=false,
      d=>d.observations[7].state.trial=true,
      d=>d.observations[8].png=d.storage.damaged,
      d=>d.observations[19].state.reports[2].fallback=d.graphs.A.snapshotId,
      d=>d.observations[21].state.highWater--,
      d=>d.observations.splice(-2),
    ];
    for(const change of controls){
      const copy=structuredClone(data);
      change(copy);
      assert.throws(()=>check(copy),assert.AssertionError);
    }
    console.log(bundler,platform,'전송',data.graphs.B.wireBytes,'재사용',data.storage.bytes,
      '나머지 객체와 그래프',remainder,'화면 25개와 반례',controls.length+'개 확인');
  }
}
assert.equal(binaries.size,4);
