// 일반 앱과 검증 사본의 입력을 통일한다. 구동 코드가 들어간 사본은 별도 폴더에만 둔다.
import {execFileSync} from 'node:child_process';
import assert from 'node:assert/strict';
import {existsSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

const [dest,source,bundler,platform,mode]=process.argv.slice(2);
assert.ok(!mode||mode==='selection'||mode==='readonly'||mode==='range'||mode==='read'||mode==='event'||mode==='notice');
assert.ok(dest&&source&&['vite','rspack'].includes(bundler)&&['android','ios'].includes(platform));
const root=resolve(dest),app=join(root,'app'),out=join(root,'out');
mkdirSync(root,{mode:0o700});
mkdirSync(app);
writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'}));
const inputs={};
for(const name of ['App.jsx','App.css']){
  const data=readFileSync(new URL(name==='App.css'?'../keyboard/App.css':mode==='notice'?'../selection-events/Editor.jsx':mode==='event'?'../editor-input/Editor.jsx':mode==='read'?'../selection-read/Editor.jsx':mode==='range'?'../input-range/Editor.jsx':mode==='readonly'?'../readonly/App.jsx':mode?'../selection/App.jsx':name,import.meta.url));
  writeFileSync(join(app,name),data);
  inputs[name]=digest(data);
}
const cli=resolve(source,'packages/cli/src/main.mjs');
const args=['build','--project',app,'--platform',platform,'--bundler',bundler,'--out',out,'--json'];
const {data}=JSON.parse(execFileSync(process.execPath,[cli,...args],{cwd:resolve(source),encoding:'utf8',stdio:['ignore','pipe','inherit']}));
for(const file of data.files){
  const buf=readFileSync(join(out,file.name));
  assert.equal(digest(buf),file.sha256);
  assert.equal(buf.length,file.bytes);
}
const host=platform==='ios'?'ios.mm':'SpinonActivity.java';
const native=digest(readFileSync(resolve(source,'packages/cli/native',host)));
const marker=resolve(source,'ime-'+platform+'.json');
const driven=existsSync(marker);
const hashes=driven?JSON.parse(readFileSync(marker)):{source:native};
assert.equal(driven?hashes.fixture:hashes.source,native);
const code=platform==='ios'?readFileSync(join(out,'Spinon.app/Spinon')):
  execFileSync('unzip',['-p',join(out,'Spinon.apk'),'classes*.dex'],{maxBuffer:32*1024*1024});
for(const name of ['ime-step','checkComposition'])assert.equal(code.includes(name),driven);
hashes.binary=digest(code);
writeFileSync(join(root,'build.json'),JSON.stringify({platform,bundler,files:data.files,inputs,hashes},null,2)+'\n',{flag:'wx'});
console.log(platform,bundler,'입력과 빌드 파일 확인');
