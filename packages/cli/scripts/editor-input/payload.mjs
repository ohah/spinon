// 플랫폼별 실행 파일에 같은 앱과 HTML이 한 번씩 포함되는지 검사한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

const [record,...paths]=process.argv.slice(2);
const notices=['--selection-events','--editor-focus'].includes(paths[0]),direction=paths[0]==='--selection-direction';
const controls=['--required','--validity'].includes(paths[0]);
const state=['--editor-state','--editor-eligibility','--tap-state'].includes(paths[0]);
if(notices||direction||state||controls)paths.shift();
const payload={};
for(const root of paths){
  const name=readFileSync(join(root,'report.json'));
  const {platform,files,mode,renderer,diagnostics}=JSON.parse(name);
  assert.ok(['android','ios'].includes(platform));
  assert.deepEqual([mode,renderer,diagnostics],['production','document',[]]);
  const android=platform==='android';
  const unzip=part=>execFileSync('unzip',['-p',join(root,'Spinon.apk'),part],{maxBuffer:96*1024*1024});
  const host=android?unzip('lib/arm64-v8a/libcounter.so'):readFileSync(join(root,'Spinon.app/Spinon'));
  const editor=android?unzip('classes*.dex'):host;
  const binary=digest(host);
  const id=JSON.parse(readFileSync(join(root,'preview.json'))).id;
  assert.match(id,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
  assert.ok(!Object.hasOwn(payload,id));
  assert.deepEqual(files.map(f=>f.name),['app.js','app.js.map','shell.html']);
  for(const file of files){
    const buf=readFileSync(join(root,file.name));
    assert.equal(file.bytes,buf.length);
    assert.equal(digest(buf),file.sha256);
    if(file.name.endsWith('.map'))continue;
    const offset=host.indexOf(buf);
    assert.ok(offset>=0);
    assert.equal(host.lastIndexOf(buf),offset);
  }
  const fixture=editor.includes('checkComposition');
  assert.equal(fixture,editor.includes('ime-step'));
  payload[id]={platform,files,binary,editor:digest(editor),fixture,diagnostic:editor.includes('SpinonEvt')};
}
assert.equal(paths.length,controls?12:direction||state?14:notices?16:19);
writeFileSync(join(record,'payload.json'),JSON.stringify(payload,null,2)+'\n',{flag:'wx'});
