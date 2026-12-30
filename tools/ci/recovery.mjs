// 전송 한도와 임시 저장 한도의 설치물 검사는 수집 중에만 실행한다.
import assert from 'node:assert/strict';
import {constants,copyFileSync,lstatSync,mkdirSync,readdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {fingerprint} from '../conformance/catalog.mjs';
import {screenshots} from './update-result.mjs';
import {verifyScreens} from './recovery-screens.mjs';

const profiles=['limit','staging'];
const bundlers=['vite','rspack'];
const platforms=['android','ios'];
const apps=bundlers.flatMap(bundler=>platforms.map(platform=>({bundler,platform})));
const common=['result.json',...screenshots.map(name=>name+'.png')];
const files={
  limit:[...common,'over.png','over-tap.png'],
  staging:[...common,'empty.png','empty-tap.png','damaged.png','damaged-tap.png','build.json','B-manifest.json'],
};
const read=path=>readFileSync(path,'utf8');

function binaries(text){
  const rows=text.trim().split('\n').map(line=>JSON.parse(line));
  assert.equal(rows.length,apps.length);
  for(const [i,{binary,policy}] of rows.entries()){
    assert.deepEqual(rows[i],{...apps[i],binary,policy});
    assert.match(binary,/^[a-f0-9]{64}$/);
    assert.match(policy,/^[a-f0-9]{64}$/);
  }
  assert.equal(new Set(rows.map(row=>row.binary)).size,apps.length);
  return rows;
}

function recordLimit(work,dest,run){
  const rows=binaries(run('verify-ota-limit.mjs',[work,'--binaries'],true));
  for(const {bundler,platform} of apps){
    const from=join(work,bundler,platform),to=join(dest,bundler,platform);
    assert.ok(lstatSync(from).isDirectory());
    const {device}=JSON.parse(read(join(from,'result.json')));
    const preview=JSON.parse(read(join(from,'A','preview.json')));
    assert.deepEqual(preview,{id:device.app,app:platform==='ios'?'Spinon.app':'Spinon.apk',dev:false},
      '전송 한도 시험의 설치 대상 불일치');
    mkdirSync(to,{recursive:true});
    for(const name of files.limit){
      const source=join(from,name);
      assert.ok(lstatSync(source).isFile());
      copyFileSync(source,join(to,name),constants.COPYFILE_EXCL);
    }
  }
  writeFileSync(join(dest,'binaries.jsonl'),rows.map(row=>JSON.stringify(row)+'\n').join(''),{flag:'wx'});
}

export function collectRecovery(work,records,{android,ios,socket},run){
  const errors=[];
  for(const profile of profiles){
    try {
      const local=join(work,profile),dest=join(records,profile);
      mkdirSync(local);
      mkdirSync(dest);
      for(const bundler of bundlers){
        run('check-ota-app.mjs',[join(local,bundler),android,ios,socket,bundler,profile]);
      }
      if(profile==='limit')recordLimit(local,dest,run);
      else run('verify-ota-staging.mjs',[dest,'--record',local]);
    } catch (cause) {
      errors.push(new Error(profile+' 복구 수집 실패',{cause}));
    }
  }
  if(errors.length)throw new AggregateError(errors,'OTA 복구 수집이 완료되지 않았습니다');
}

// 지문 계산은 문서 파일을 제외하므로 허용한 폴더와 파일 목록도 별도로 검사한다.
function directory(path,names){
  assert.ok(lstatSync(path).isDirectory());
  assert.deepEqual(readdirSync(path).sort(),[...names].sort());
}

export function recoveryReport(records,run){
  directory(records,profiles);
  const updates=[],installations=new Set();
  for(const profile of profiles){
    const dir=join(records,profile);
    directory(dir,profile==='limit'?[...bundlers,'binaries.jsonl']:bundlers);
    for(const bundler of bundlers)directory(join(dir,bundler),platforms);
    for(const {bundler,platform} of apps){
      const folder=join(dir,bundler,platform);
      directory(folder,files[profile]);
      for(const name of files[profile])assert.ok(lstatSync(join(folder,name)).isFile());
    }
  }
  const stats=fingerprint(records);
  assert.equal(stats.files,209);
  const installed=binaries(read(join(records,'limit','binaries.jsonl')));
  for(const profile of profiles){
    const dir=join(records,profile);
    // 기존 검사기가 화면과 상태 전이, 손상 대조군까지 확인해야 결과를 요약한다.
    run('verify-ota-'+profile+'.mjs',[dir],true);
    for(const [index,{bundler,platform}] of apps.entries()){
      const path=join(dir,bundler,platform);
      const data=JSON.parse(read(join(path,'result.json')));
      const {binary,policy}=profile==='limit'?installed[index]:JSON.parse(read(join(path,'build.json')));
      assert.match(data.device.app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
      assert.ok(!installations.has(data.device.app),'복구 시험의 앱 식별자 중복');
      installations.add(data.device.app);
      verifyScreens(path,profile,data);
      const recover=data.observations.find(row=>row.name==='recover');
      updates.push({profile,bundler,platform,binary,policy,observations:data.observations.length,
        recoveries:recover.state.reports.length,wireBytes:data.graphs.B.wireBytes,
        ...(profile==='limit'?{limit:data.size.limit,rejectedBytes:data.size.raw.wireBytes}:
          {staging:data.storage.staging,reusedBytes:data.storage.bytes})});
    }
  }
  assert.deepEqual(fingerprint(records),stats);
  return {version:'0.1.0-draft',...stats,updates};
}
