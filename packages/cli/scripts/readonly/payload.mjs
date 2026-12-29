// Android의 편집기(DEX)와 앱을 담은 공유 라이브러리를 나누어 기록한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

const [dest,...outputs]=process.argv.slice(2);
const keys=['android-vite','android-rspack','ios-vite','ios-rspack','editor-android','editor-ios'];
assert.equal(outputs.length,keys.length);
const records={};
for(const [i,out] of outputs.entries()){
  const key=keys[i];
  const load=name=>readFileSync(join(out,name));
  const extract=name=>execFileSync('unzip',['-p',join(out,'Spinon.apk'),name],{maxBuffer:128*1024*1024});
  const android=key.includes('android');
  const host=android?extract('lib/arm64-v8a/libcounter.so'):load('Spinon.app/Spinon');
  const code=android?extract('classes*.dex'):host;
  for(const name of ['ime-step','checkComposition'])assert.equal(code.includes(name),key.startsWith('editor-'));
  const data={binary:digest(code),host:digest(host)};
  for(const name of ['app.js','shell.html']){
    const file=load(name);
    assert.ok(file.length>0);
    const offset=host.indexOf(file);
    assert.ok(offset>=0);
    assert.equal(host.lastIndexOf(file),offset);
    data[name]=digest(file);
  }
  records[key]=data;
}
writeFileSync(dest,JSON.stringify(records,null,2)+'\n',{flag:'wx'});
