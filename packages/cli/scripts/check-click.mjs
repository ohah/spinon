import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from './record-host.mjs';
import {simctl} from '../src/common.mjs';
import {compare,measure} from './observers/reference.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler,scenario]=process.argv.slice(2);
const kind=(android==='--verify'?ios:scenario)??'click';
assert.ok(['click','observers'].includes(kind));
const observing=kind==='observers';
const root=resolve(dir);
const read=name=>readFileSync(join(root,name));
const app=fileURLToPath(new URL('./'+kind+'/',import.meta.url));
const source=Object.fromEntries(['App.jsx','App.css','spinon.json'].map(file=>[file,digest(readFileSync(join(app,file)))]));
const steps=observing?
  ['0 FRI100 1/1','1 RI50 2/2','2 I0 2/3','3 I100 2/4','4 - 2/4','5 RI100 3/5']:
  ['합성 0','합성 0','기록 1 CTBRD 1','기록 2 C 1','기록 3 CTBRP 2','기록 4 R 3'];
const platforms=['web','android','ios'];
const labels=rows=>rows.map(r=>r.label).filter(Boolean);
const scales={web:1,android:2.625,ios:3};
let maxError=0;
const matches=(label,n)=>(observing?label.replace(/R\d+\.\d{5}x\d+\.\d{5}/,'R'):label)===steps[n];
function validate(rows,n,platform,device,reference){
  const results=labels(rows).filter(label=>matches(label,n));
  assert.equal(results.length,1);
  if(observing){
    assert.equal(device.scale,scales[platform]);
    maxError=Math.max(maxError,compare(reference,device.scale,results[0],n));
  }
  const buttons=rows.filter(r=>r.tag==='button'||r.role?.endsWith('Button'));
  if(observing){
    assert.equal(buttons.length,1);
    const [button]=buttons;
    assert.ok(button.enabled&&button.label==='다음'&&button.frame?.width>0&&button.frame.height>0);
    return button.frame;
  }
  assert.equal(buttons.length,2);
  for(const button of buttons){
    assert.ok(button.frame?.width>0&&button.frame.height>0);
    assert.equal(button.enabled,button.label==='실행');
  }
  assert.deepEqual(buttons.map(b=>b.label).sort(),['실행','정지']);
  return buttons.find(b=>b.label===(n===0?'정지':'실행')).frame;
}
if(android==='--verify'){
  for(const name of ['vite','rspack']) for(const platform of platforms){
    const build=JSON.parse(read(name+'/'+platform+'.json'));
    assert.equal(build.bundler,name);
    assert.deepEqual(build.source,source);
    assert.match(build.device.version,({web:/HeadlessChrome\/159\./,ios:/^iOS 26\.2$/,android:/^17$/})[platform]);
    assert.deepEqual(build.files.map(f=>f.name).sort(),['app.js','app.js.map',platform==='web'?'index.html':'shell.html']);
    for(const f of build.files) assert.match(f.sha256,/^[a-f0-9]{64}$/);
    for(const n of steps.keys()){
      const base=name+'/'+platform+'-'+n;
      validate(JSON.parse(read(base+'.json')),n,platform,build.device,build.reference);
      assert.equal(read(base+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    }
  }
  if(!observing) for(const [name,first] of [['vite','button'],['rspack','link']]){
    const raw=read(name+'/activation.json'),result=JSON.parse(raw);
    // 이전 수집본 두 개에는 버튼 전파만 있다. 새 실행은 링크 이벤트도 검사한다.
    const previous=digest(raw)===({
      vite:'85b92c9e094082533686a08a7f0e8fff3505262ea903ccdfd4f413b2a8932edf',
      rspack:'692d6ea225a27e231b4fa6ec56352b380bb3ad4f97ec8c9fa6d909108c414839',
    })[name];
    if(!previous)assert.equal(result.eventSource,digest(readFileSync(new URL('./activation/Button.jsx',import.meta.url))));
    assert.equal(result.bundler,name);
    assert.equal(result.first,first);
    assert.equal(result.mode,'--queue');
    assert.equal(result.events,'--dom');
    assert.match(result.native,/^[a-f0-9]{64}$/);
    const old=['이전 버튼','이전 링크'];
    if(first==='link') old.reverse();
    assert.deepEqual(result.rows,[
      {saved:false,count:'누계 0 0 0'},
      ...[...old,'비활성'].map(name=>({name,count:'누계 0 0 0',accepted:false})),
      {name:'새 버튼',count:'누계 0 0 0',accepted:true},
      {name:'새 버튼',count:'누계 1 0 1',accepted:false},
      {name:'새 링크',count:'누계 1 0 1',accepted:true},
      {count:previous?'누계 1 1 1':'누계 1 1 2'},
    ]);
    assert.equal(read(name+'/activation.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  }
  console.log(observing?'크기와 교차 관찰 6개 앱 36단계, 최대 오차 '+maxError:'버튼 전파 6개 앱 36단계와 UIKit 2회 확인');
} else {
  assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET&&['vite','rspack'].includes(bundler));
  assert.match(android,/^emulator-\d+$/);
  assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
  mkdirSync(root,{mode:0o700});
  const save=(name,value)=>writeFileSync(join(root,name+'.json'),JSON.stringify(value,null,2)+'\n');
  const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
  const refs={};
  if(observing)for(const platform of platforms)refs[platform]=await measure(scales[platform]);
  for(const platform of platforms){
    const reference=refs[platform];
    const out=join(root,platform),web=platform==='web';
    const {data}=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--platform',platform,
      '--bundler',bundler,'--out',out,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']}));
    const load=file=>readFileSync(join(out,file));
    for(const file of data.files) assert.equal(digest(load(file.name)),file.sha256);
    if(platform==='ios') assert.ok(!execFileSync('xcrun',[...simctl,'listapps',ios],{encoding:'utf8'}).includes('dev.spinon.preview.'));
    const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),platform==='android'?android:ios,socket);
    try {
      const device=await host.start();
      save(platform,{device,bundler,source,files:data.files,reference});
      for(const n of steps.keys()){
        let rows;
        for(let i=0;i<20;i++){
          await sleep(i?240:650);
          rows=host.observe(observing?'관찰 확인':'버튼 확인');
          if(labels(rows).some(s=>matches(s,n))||labels(rows).some(s=>s.includes('오류'))) break;
        }
        const name=platform+'-'+n;
        save(name,rows);
        host.capture(join(root,name+'.png'));
        console.log(platform,n,labels(rows).join('|'));
        const {x,y,width,height}=validate(rows,n,platform,device,reference);
        if(n+1<steps.length) host.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
      }
    } finally {await host.close();}
  }
}
