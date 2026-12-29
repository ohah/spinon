// iOS 26.2의 한국어 입력기에서 저장한 화면과 접근성 트리 전용 검사다.
import assert from 'node:assert/strict';
import {readFileSync,realpathSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../src/graph-files.mjs';

const evidence=fileURLToPath(new URL('../../../../spec/internal/evidence/',import.meta.url));
const original=join(evidence,'u06-enter-key-2026-12-29');
const previous='535f7208aa5ee40d6fd2e3400a4e7a78721c72b46c9a7c039fcae2a12220fea6';
const hints=['default','DONE','go','next','previous','enter','send','default','search','default'];
const labels=['이동','완료','이동','다음','Return 키','Return 키','전송','이동','검색','Return 키'];
const read=path=>JSON.parse(readFileSync(path));
function sequence(old){
  const steps=[['start',0,null],['tap',0,'Code'],['numeric',0,'숫자'],['seven',0,'7'],['1',1,'3']];
  if(old)steps.push(['letters',1,'문자']);
  steps.push(['dismiss',1,old?'이동':'완료'],['reopen',1,'Code']);
  for(let i=2;i<=9;i++)steps.push(['after-'+i,i,'Next'],[String(i),i,'Code']);
  return steps;
}
function selected(rows,key){
  const role=key==='Code'?'AXTextField':'AXButton';
  const items=rows.filter(row=>row.AXLabel===key&&row.role===role&&row.enabled);
  assert.equal(items.length,1,key);
  const {x,y,width,height}=items[0].frame;
  assert.ok(x>=0&&width>0&&height>0&&x+width<=402&&y+height<=874);
  assert.ok(key==='Code'||key==='Next'?y<200:y>470);
}
function screen(rows,name,i,old){
  const value=i>=2?'A73':i?'73':name==='seven'?'7':'';
  const [app,title,input,next,status,...keys]=rows;
  assert.equal(app.role,'AXApplication');
  assert.equal(app.AXLabel,'스피논');
  assert.equal(title.AXLabel,'Keyboard');
  assert.equal(input.role,'AXTextField');
  assert.equal(input.AXLabel,'Code');
  assert.equal(input.enabled,true);
  assert.equal(input.AXValue,value);
  assert.equal(next.role,'AXButton');
  assert.equal(next.AXLabel,'Next');
  assert.equal(next.enabled,i<9);
  assert.equal(status.role,'AXStaticText');
  assert.equal(status.AXLabel,i+' '+hints[i]+' '+(value||'-'));
  if(name==='start'||name==='dismiss'||name.startsWith('after-')){
    assert.equal(keys.length,0);
    return;
  }
  const buttons=keys.filter(r=>r.role==='AXButton'&&r.enabled);
  const action=buttons.filter(({frame:f})=>f.x>291&&f.y>735&&f.y<785);
  assert.deepEqual(action.map(r=>r.AXLabel),[old&&i<8?'이동':labels[i]]);
  const has=label=>buttons.some(r=>r.AXLabel===label);
  const numeric=name==='numeric'||name==='seven'||(old&&name==='1');
  assert.ok(numeric?has('문자')&&has('7')&&has('3'):has('숫자')&&has('ㄱ'));
  if(!numeric){
    assert.equal(has('.'),i===8||(i<8&&(old||[0,2,7].includes(i))));
    assert.equal(has('@'),i===8);
  }
}
function check(version,bundler,{root,updated,ids,binaries}){
  const old=version==='before';
  const dir=join(root,version,bundler);
  const record=read(join(dir,'record.json'));
  assert.equal(record.version,version);
  assert.equal(record.bundler,bundler);
  assert.deepEqual(record.device,{model:'iPhone 17 Pro',version:'iOS 26.2',locale:'ko_KR',scale:3,viewport:[402,874]});
  assert.equal(record.host,old?previous:updated);
  assert.match(record.app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
  assert.match(record.binary,/^[0-9a-f]{64}$/);
  ids.add(record.app);
  binaries.add(record.binary);
  const build=read(join(original,bundler,'ios','build.json'));
  assert.equal(record.app===build.device.app,old);
  assert.deepEqual(record.files,build.files);
  assert.deepEqual(record.source,build.source);
  if(bundler==='vite')assert.deepEqual(record.files,read(join(root,'field','build.json')).files);
  const steps=sequence(old);
  assert.deepEqual(record.steps.map(r=>r.name),steps.map(([name])=>name));
  let rows;
  for(const [index,[name,i,tap]] of steps.entries()){
    if(tap)selected(rows,tap);
    const json=readFileSync(join(dir,name+'.json'));
    const png=readFileSync(join(dir,name+'.png'));
    assert.equal(digest(json),record.steps[index].json);
    assert.equal(digest(png),record.steps[index].png);
    assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[1206,2622]);
    rows=JSON.parse(json);
    screen(rows,name,i,old);
  }
}
// 변형 시험은 복사 전 원본의 기준을 사용한다. 새 기록은 현재 호스트와 대조한다.
export function verifyScreen(root,base=root){
  const updated=base===join(evidence,'u06-keyboard-screen-2026-12-29')
    ? 'bbba667726321e549d5885c7c046a052625f417ccfc9afd9480ee691956d2bf2'
    : digest(readFileSync(new URL('../../native/ios.mm',import.meta.url)));
  const ids=new Set(),binaries=new Set();
  for(const version of ['before','after'])for(const b of ['vite','rspack'])check(version,b,{root,updated,ids,binaries});
  assert.equal(ids.size,4);
  assert.equal(binaries.size,4);
}

if(process.argv[1]&&realpathSync(process.argv[1])===fileURLToPath(import.meta.url)){
  assert.equal(process.argv.length,3);
  verifyScreen(resolve(process.argv[2]));
  console.log('iOS 한국어 키보드 · 앱 4개 · 변경 전 48단계 · 변경 후 46단계');
}
