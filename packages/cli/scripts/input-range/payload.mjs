// 수집한 JS와 HTML이 실제 네이티브 앱에 들어갔는지 확인한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

const [dest,...paths]=process.argv.slice(2);
const selectionRead=paths[0]==='--selection-read';
if(selectionRead)paths.shift();
const result={};
for(const p of ['android','ios']){
  const keys=selectionRead?['before-'+p+'-rspack','after-'+p+'-vite','after-'+p+'-rspack','editor-'+p]:
    ['before-'+p,'buttons/'+p+'-vite','buttons/'+p+'-rspack','focused/'+p+'-vite','focused/'+p+'-rspack','editor-'+p];
  for(const key of keys){
    const dir=paths.shift();
    const read=file=>readFileSync(join(dir,file));
    const extract=file=>execFileSync('unzip',['-p',join(dir,'Spinon.apk'),file],{maxBuffer:128*1024*1024});
    const android=p==='android';
    const app=android?read('Spinon.apk'):read('Spinon.app/Spinon');
    const host=android?extract('lib/arm64-v8a/libcounter.so'):app;
    const editor=android?extract('classes*.dex'):host;
    for(const name of ['ime-step','checkComposition'])assert.equal(editor.includes(name),key.startsWith('editor-'));
    const files=JSON.parse(read('report.json')).files;
    for(const file of files){
      const bytes=read(file.name);
      assert.equal(bytes.length,file.bytes);
      assert.equal(digest(bytes),file.sha256);
      if(file.name!=='app.js.map'){
        const offset=host.indexOf(bytes);
        assert.ok(offset>=0);
        assert.equal(host.lastIndexOf(bytes),offset);
      }
    }
    result[key]={app:digest(app),host:digest(host),editor:digest(editor),files};
  }
}
assert.equal(paths.length,0);
writeFileSync(dest,JSON.stringify(result,null,2)+'\n',{flag:'wx'});
