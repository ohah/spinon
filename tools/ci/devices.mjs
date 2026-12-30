// 수집과 재검사는 명령부터 분리한다. 장치와 임시 앱, 업데이트 패킷은 보관본에 포함하지 않는다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {constants,copyFileSync,lstatSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {fingerprint} from '../conformance/catalog.mjs';
import {collectRecovery,recoveryReport} from './recovery.mjs';
import {checkUpdate,screenshots} from './update-result.mjs';

const scripts=fileURLToPath(new URL('../../packages/cli/scripts/',import.meta.url));
const bundlers=['vite','rspack'];
const platforms=['android','ios'];
const json=file=>JSON.parse(readFileSync(file,'utf8'));
const command=(file,args,read=false)=>execFileSync(process.execPath,[join(scripts,file),...args],
  {encoding:'utf8',stdio:read?['ignore','pipe','inherit']:'inherit'});

export function parse(args){
  const [mode,path,android,ios,socket]=args;
  assert.ok(path&&path.trim()&&!path.startsWith('-'),'폴더를 지정하세요');
  const soak=mode==='--soak'||mode==='--verify-soak';
  const recovery=mode==='--recovery'||mode==='--verify-recovery';
  const live=mode==='--run'||mode==='--soak'||mode==='--recovery';
  if(live){
    assert.equal(args.length,soak?4:5);
    assert.match(android,/^emulator-\d+$/);
    assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
    if(!soak)assert.ok(socket.trim());
  }else{
    assert.ok(mode==='--verify'||mode==='--verify-soak'||mode==='--verify-recovery',
      '--run, --soak, --recovery, --verify, --verify-soak, --verify-recovery 중 하나를 지정하세요');
    assert.equal(args.length,2);
  }
  return {dir:resolve(path),mode,soak,recovery,live,android,ios,socket};
}

export function leakStatus(scans){
  assert.equal(scans.length,2);
  if(scans.some(s=>s.leaks>0||s.bytes>0))return 'detected';
  return scans.every(s=>s.status===0&&s.leaks===0&&s.bytes===0)?'zero':'unavailable';
}

// 기존 수집본의 단계만으로는 홈 전환 시점의 앱 상태를 추론할 수 없다.
export function checkTransitions(steps){
  const totals={background:0,suspended:0};
  const cycles=steps.filter(s=>s.stage==='cycle');
  assert.equal(cycles.length,30);
  for(const {screens} of cycles){
    const records=screens.filter(s=>Object.hasOwn(s,'transition'));
    assert.equal(records.length,1);
    assert.equal(records[0].phase,'active');
    const {transition}=records[0];
    assert.ok(Array.isArray(transition)&&transition.length>=2);
    assert.equal(transition.at(-2),'home');
    for(const [index,state] of transition.slice(0,-2).entries()){
      assert.ok(state==='foreground'||state==='unknown');
      if(index)assert.notEqual(state,transition[index-1]);
    }
    const end=transition.at(-1);
    assert.ok(end==='background'||end==='suspended');
    totals[end]++;
  }
  return totals;
}

function archive(source,dest,files){
  assert.ok(lstatSync(source).isDirectory());
  mkdirSync(dest,{recursive:true});
  for(const name of files){
    const file=join(source,name);
    assert.ok(lstatSync(file).isFile());
    copyFileSync(file,join(dest,name),constants.COPYFILE_EXCL);
  }
}

// 한 기기에서 실패해도 독립된 다른 기기의 결과는 보존한다. 전체 요약은 양쪽 성공 후에만 쓴다.
export function collectSoak(work,records,ids,run=command,copy=archive){
  const errors=[];
  for(const p of ['ios','android']){
    try {
      const folder=join(work,p);
      run('lifecycle/run.mjs',[folder,p,ids[p],'full']);
      copy(folder,join(records,p),['initial.png','end.png','recovered.png','run.json']);
    } catch (error) {
      errors.push(new Error(p+' 장시간 수집 실패',{cause:error}));
    }
  }
  if(errors.length)throw new AggregateError(errors,'장시간 수집이 완료되지 않았습니다');
}

function collect({dir,android,ios,socket,soak,recovery}){
  assert.ok(process.env.SPINON_SIM_DEVICE_SET,'전용 Simulator 세트를 지정하세요');
  if(!soak)assert.ok(lstatSync(socket).isSocket(),'idb 소켓을 확인하세요');
  mkdirSync(dir,{mode:0o700});
  const work=join(dir,'build'),records=join(dir,'records');
  mkdirSync(work);
  mkdirSync(records);
  const ids={android,ios};
  if(recovery)return collectRecovery(work,records,{android,ios,socket},command);
  if(soak)return collectSoak(work,records,ids);
  const stages=Array.from({length:6},(_,i)=>['stage-'+i+'.json','stage-'+i+'.png']).flat();
  for(const b of bundlers){
    const folder=join(work,'png',b);
    mkdirSync(folder,{recursive:true});
    for(const p of ['web',...platforms]){
      const dest=join(folder,p);
      const args=p==='web'?[]:[ids[p],socket];
      command('png/run.mjs',[dest,b,p,...args]);
      archive(dest,join(records,'png',b,p),['build.json',...stages]);
    }
  }
  mkdirSync(join(work,'ota'));
  for(const b of bundlers){
    const folder=join(work,'ota',b);
    command('check-ota-app.mjs',[folder,android,ios,socket,b,'styles']);
    for(const p of platforms){
      archive(join(folder,p),join(records,'ota',b,p),['result.json',...screenshots.map(s=>s+'.png')]);
    }
  }
}

export function report(records,soak){
  const stats=fingerprint(records);
  assert.equal(stats.files,soak?8:166);
  const common={version:'0.1.0-draft',...stats};
  if(soak){
    const measurements=platforms.map(p=>{
      const folder=join(records,p);
      const result=JSON.parse(command('lifecycle/check.mjs',[folder],true));
      assert.equal(result.platform,p);
      const run=json(join(folder,'run.json'));
      assert.equal(run.kind,'full');
      const {platform,cycles,taps,investigate,stats,scans}=result;
      return {platform,cycles,taps,investigate,stats,
        ...(platform==='ios'?{home:checkTransitions(run.steps)}:{}),
        leaks:platform==='ios'?leakStatus(scans):'not-measured'};
    });
    return {...common,measurements};
  }
  const png=JSON.parse(command('png/verify.mjs',[join(records,'png')],true));
  assert.equal(png.length,6);
  const updates=bundlers.flatMap(b=>platforms.map(p=>{
    const path=join(records,'ota',b,p);
    return checkUpdate(path,b,p,json(join(path,'result.json')));
  }));
  return {...common,images:png.map(({bundler,platform,steps})=>({bundler,platform,steps:steps.length})),updates};
}

export function main(options){
  const {dir,live,soak}=options;
  if(live)collect(options);
  assert.ok(lstatSync(dir).isDirectory());
  const records=join(dir,'records');
  const summary=options.recovery?recoveryReport(records,command):report(records,soak);
  const file=join(dir,'summary.json');
  if(live)writeFileSync(file,JSON.stringify(summary,null,2)+'\n',{flag:'wx'});
  else {
    assert.ok(lstatSync(file).isFile());
    assert.deepEqual(summary,json(file));
  }
  console.log(live?'전용 기기 새 실행':'보관본 대조',JSON.stringify(summary));
  if(!soak)return 0;
  const [android,ios]=summary.measurements;
  if(ios.leaks==='detected')return 1;
  if(ios.leaks==='unavailable'||ios.investigate||android.investigate)return 2;
  return 0;
}

if(import.meta.main)process.exitCode=main(parse(process.argv.slice(2)));
