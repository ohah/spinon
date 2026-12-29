// 같은 앱 코드를 실행한 두 버전의 모바일 호스트와 패키지 안의 파일을 대조한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

const [dest,before,after]=process.argv.slice(2);
const records={};
for(const [key,root] of [['before/vite',before],['vite',after],['rspack',after]]){
  const dir=join(root,key.split('/').at(-1));
  const apps={};
  for(const platform of ['android','ios']){
    const out=join(dir,platform);
    const extract=name=>execFileSync('unzip',['-p',join(out,'Spinon.apk'),name],{maxBuffer:128*1024*1024});
    const android=platform==='android';
    const host=android?extract('lib/arm64-v8a/libcounter.so'):readFileSync(join(out,'Spinon.app/Spinon'));
    const data={host:digest(host)};
    if(android)data.dex=digest(extract('classes*.dex'));
    for(const name of ['app.js','shell.html']){
      const file=readFileSync(join(out,name));
      const offset=host.indexOf(file);
      assert.ok(file.length>0&&offset>=0);
      assert.equal(host.lastIndexOf(file),offset);
      data[name]=digest(file);
    }
    apps[platform]=data;
  }
  records[key]=apps;
}
writeFileSync(dest,JSON.stringify(records,null,2)+'\n',{flag:'wx'});
