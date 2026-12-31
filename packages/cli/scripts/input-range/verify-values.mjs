// 보관 결과를 실행하지 않는다. 저장소의 고정 생성기만 임시 폴더에 비교 코드를 만든다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtempSync,readFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';

const root=fileURLToPath(new URL('../../../../',import.meta.url));
const scripts=join(root,'packages/cli/scripts');
const revision=readFileSync(join(root,'tools/v8/v8-revision.txt'),'utf8').trim();
const hash=file=>createHash('sha256').update(readFileSync(file)).digest('hex');
const read=(dir,name)=>JSON.parse(readFileSync(join(dir,name+'.json'),'utf8'));
const folders=process.argv.slice(2);
assert.equal(folders.length,3);
const [range,custom,current]=folders.map(dir=>read(dir,'sessions'));
const [first,second,third]=folders.map(dir=>read(dir,'chrome'));

function checkRows(rows,size){
  assert.equal(rows.length,size);
  assert.equal(new Set(rows.map(row=>row[0])).size,size);
}
function browser(data,size){
  assert.equal(data.compat,'CSS1Compat');
  assert.match(data.userAgent,/HeadlessChrome\/159\./);
  checkRows(data.rows,size);
}
function observations(){
  assert.match(first.product,/^Chrome\/159\./);
  const {results,emptyValue,sameLine,cleared,receiver}=first.observation;
  checkRows(results,51);
  assert.equal(receiver,'TypeError');
  assert.deepEqual(emptyValue,['',0,0,'none']);
  assert.deepEqual(cleared,emptyValue);
  assert.deepEqual(sameLine,['abc',1,2,'backward']);
  assert.deepEqual(results[33],['line-break','ok','aAbcd',1,5,'none','']);
  assert.equal(results.find(([id])=>id==='reverse')[1],'IndexSizeError');
  browser(second,27);
  assert.deepEqual(second.rows[11],['clone','10011011','']);
  assert.deepEqual(second.rows[22],['events',0,false,true,[
    ['capture',1,true],['target',2,true,false,true,'once']]]);
  browser(third,39);
  assert.deepEqual(third.rows[12],['copy','next','next','a한bc',0,0,'none','10001']);
  assert.deepEqual(third.rows[18],['empty-same','preset','preset','',0,0,'none','11110']);
  for(const row of third.rows){
    if(row.length!==8)continue;
    const [id,attr,initial,value,,,,flags]=row;
    assert.equal(initial,attr??'',id);
    const present=Number(attr!==null), empty=Number(value==='');
    assert.equal(flags,[present,empty,empty,empty,1-empty].join(''),id);
  }
}

function checkRange(){
  assert.equal(range.v8Revision,revision);
  assert.equal(range.fixtureSha256,hash(join(root,'examples/bootstrap/range-text.fixture.mjs')));
  assert.equal(range.chromeSha256,hash(join(folders[0],'chrome.json')));
  assert.deepEqual(range.sessions.map(({os,triple,stdout})=>[os,triple,stdout]),[
    ['Android AVD API 37','aarch64-linux-android','browser_apis=matched'],
    ['iOS 26.2 Simulator','aarch64-apple-ios-sim','browser_apis=matched'],
  ]);
  const binaries=range.sessions.flatMap(r=>[r.sessionSha256,r.ffiSha256]);
  for(const digest of binaries)assert.match(digest,/^[a-f0-9]{64}$/);
  assert.equal(new Set(binaries).size,4);
}

function checkRuns(record,names,android){
  assert.equal(record.v8,revision);
  const expected=[];
  const devices=[['ios-session','iPhone 16 · iOS 26.2 Simulator'],['android-session',android]];
  for(const [executable,device] of devices)for(const round of [1,2])for(const script of names){
    expected.push({device,round,executable,script,stdout:'browser_apis=matched\n'});
  }
  assert.deepEqual(record.runs,expected);
  const keys=[...names,'ios-session','android-session','ios.gn','android.gn'];
  assert.deepEqual(Object.keys(record.sha256).sort(),keys.sort());
  const hashes=Object.values(record.sha256);
  for(const digest of hashes)assert.match(digest,/^[a-f0-9]{64}$/);
  assert.equal(new Set(hashes).size,keys.length);
}

function bundles(){
  const dir=mkdtempSync(join(tmpdir(),'spinon-input-'));
  function make(name,script,args,expected){
    const file=join(dir,name);
    execFileSync(process.execPath,[join(scripts,script),...args,file],{timeout:15000});
    assert.equal(hash(file),current.sha256[name],name);
    // 생성된 비교기의 전체 기대 행이 실제로 대조하는 원문과 같은지 확인한다.
    assert.ok(readFileSync(file,'utf8').includes(JSON.stringify(expected)),name);
  }
  try{
    make('value.js','input-default-value.mjs',['session'],third.rows);
    make('validity.js','validity/custom.mjs',['session'],second.rows);
    make('range.js','input-range/bundle-text.mjs',[],first.observation);
    assert.equal(current.sha256['range.js'],range.bundleSha256);
    assert.equal(current.sha256['validity.js'],custom.sha256['custom.js']);
    assert.equal(current.sha256['limits.js'],hash(join(scripts,'input-default-value-limits.js')));
    assert.equal(custom.sha256['limits.js'],hash(join(scripts,'validity/custom-limits.js')));
    for(const platform of ['ios','android']){
      assert.equal(current.sha256[platform+'.gn'],custom.sha256[platform+'.gn']);
      assert.notEqual(current.sha256[platform+'-session'],custom.sha256[platform+'-session']);
    }
  }finally{rmSync(dir,{recursive:true,force:true});}
}

observations();
checkRange();
checkRuns(custom,['custom.js','limits.js'],'Pixel 7 · Android API 37 arm64-v8a AVD');
checkRuns(current,['value.js','range.js','validity.js','limits.js'],'Pixel 7 · Android API 37 AVD');
bundles();
console.log('한 줄 입력 117행과 모바일 세션 실행 26건 대조');
