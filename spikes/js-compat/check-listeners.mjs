import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';

import {verifyListenerLog} from './verify-listeners.mjs';

const scan=process.argv.at(-1)==='--scan';
const allocation=scan||process.argv.at(-1)==='--allocation';
const [dir,clean,probe,vite,rspack,avd,ios]=process.argv.slice(2,allocation?-1:undefined);
assert.ok(dir);
const output=resolve(dir);
const platforms=['android','ios'];
const names=['probe','base','vite','rspack'];
const strings=['requestLifecycleCollectionForTesting','cycles=24 connected=24 peer=24','--listeners'];
const handlerMarker='handler_cycles=24';
if(clean) strings.push(handlerMarker);
const symbols=['RequestLifecycleCollectionForTesting','CheckListeners'];
if(allocation){
  strings.push('rejectCollectionAllocationForTesting','--collection-allocation','S03 collection allocation target was accepted');
  symbols.push('RejectCollectionAllocationForTesting');
}
if(scan){
  strings.push('scan_ns %lld %lld %lld','--scan-cost','--scan-repeat','verified iterations=1024 hits=1024');
  symbols.push('CollectionClock','CheckScanCosts','CheckScanRepeat');
}
const call=(cmd,...args)=>execFileSync(cmd,args,{timeout:60000,maxBuffer:64*1024*1024});
const save=(name,body)=>writeFileSync(join(output,name),body,{flag:'wx'});

function inspect(arch,platform,name,path){
  const binary=readFileSync(path);
  const dynamic=allocation&&platform==='android'&&path.endsWith('.so');
  const table=call(arch,...dynamic?['--dynamic']:[],path);
  if(allocation)assert.ok(table.length>0,platform+' '+name+' 심볼 표 없음');
  const found=(keys,bytes)=>Object.fromEntries(keys.map(k=>[k,bytes.includes(k)]));
  return {platform,name,sha256:createHash('sha256').update(binary).digest('hex'),bytes:binary.length,
    strings:found(strings,binary),symbols:found(symbols,table),
    ...allocation&&{symbolTable:dynamic?'dynamic':'regular',tableBytes:table.length}};
}
if(clean) {
  const {LLVM_NM,SPINON_SIM_DEVICE_SET}=process.env;
  assert.ok(LLVM_NM&&SPINON_SIM_DEVICE_SET&&probe&&vite&&rspack);
  assert.match(avd,/^emulator-\d+$/);
  assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
  const temp=mkdtempSync(join(tmpdir(),'spinon-listeners-'));
  const rows=[];
  try {
    for(const platform of platforms){
      const file=platform+'-session';
      for(const [name,root] of Object.entries({probe,base:clean,vite,rspack})){
        let path=join(root,file);
        if(name==='vite'||name==='rspack'){
          if(platform==='ios') path=join(root,'ios/Spinon.app/Spinon');
          else {
            path=join(temp,name+'.so');
            writeFileSync(path,call('unzip','-p',join(root,'android/Spinon.apk'),'lib/arm64-v8a/libcounter.so'));
          }
        }
        rows.push(inspect(LLVM_NM,platform,name,path));
      }
    }
    save('binary-checks.json',JSON.stringify(rows,null,2)+'\n');
    const adb=(...args)=>call('adb','-s',avd,...args);
    const remote=adb('shell','mktemp -d /data/local/tmp/spinon-listener.XXXXXXXX').toString().trim();
    assert.match(remote,/^\/data\/local\/tmp\/spinon-listener\.[a-zA-Z0-9]{8}$/);
    const app=remote+'/android-session';
    try {
      adb('push',join(probe,'android-session'),app);
      adb('shell','chmod','700',app);
      save('android-gc.log',adb('shell',app,'--listeners'));
      if(allocation)save('android-alloc.log',adb('shell',app,'--collection-allocation'));
    } finally {
      adb('shell','rm','-f',app);
      adb('shell','rmdir',remote);
    }
    const run=(mode)=>call('xcrun','simctl','--set',SPINON_SIM_DEVICE_SET,'spawn',ios,resolve(probe,'ios-session'),mode);
    save('ios-gc.log',run('--listeners'));
    if(allocation)save('ios-alloc.log',run('--collection-allocation'));
  } finally { rmSync(temp,{recursive:true,force:true}); }
}

const read=file=>readFileSync(join(output,file),'utf8');
const rows=JSON.parse(read('binary-checks.json'));
assert.equal(rows.length,8);
if(!clean && rows.some(row=>Object.hasOwn(row.strings,handlerMarker))) strings.push(handlerMarker);
const handlers=strings.includes(handlerMarker);
for(const platform of platforms){
  verifyListenerLog(read(platform+'-gc.log'),handlers);
  for(const name of names){
    const row=rows.find(r=>r.name===name&&r.platform===platform);
    assert.ok(Number.isSafeInteger(row.bytes)&&row.bytes>0);
    assert.match(row.sha256,/^[a-f0-9]{64}$/);
    if(allocation){
      assert.equal(row.symbolTable,platform==='android'&&['vite','rspack'].includes(name)?'dynamic':'regular');
      assert.ok(Number.isSafeInteger(row.tableBytes)&&row.tableBytes>0);
    }
    for(const key of strings) assert.equal(row.strings[key],name==='probe',platform+' '+name+' '+key);
    for(const key of symbols) assert.equal(row.symbols[key],name==='probe',platform+' '+name+' '+key);
  }
}
if(allocation){
  const {verifyAllocation}=await import('./verify-collection.mjs');
  for(const platform of platforms)verifyAllocation(read(platform+'-alloc.log'));
  console.log('회수 보류 18회와 재시도, 세션 4개 검사');
}
if(handlers)console.log('이벤트 처리기 수명 48회, 교체 50회와 해제 2회 검사');
console.log('리스너 수명 48회와 렌더러 2회, 바이너리 8개 검사');
