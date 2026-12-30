// 일반 앱과 편집기 구동용 사본에서 같은 CLI 빌드를 사용한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../src/graph-files.mjs';
import {appFiles} from './app.mjs';

const [path,platform,bundler,copy]=process.argv.slice(2);
assert.ok(['android','ios'].includes(platform)&&['vite','rspack'].includes(bundler));
const base=fileURLToPath(new URL('../../../../',import.meta.url));
const dest=resolve(path),app=join(dest,'app'),out=join(dest,'out');
mkdirSync(dest,{mode:0o700});
mkdirSync(app);
const source=copy?resolve(copy):base;
const name='packages/cli/native/'+(platform==='android'?'SpinonActivity.java':'ios.mm');
const original=readFileSync(join(base,name),'utf8');
const content=readFileSync(join(source,name),'utf8');
const hashes={source:digest(original)};
if(copy){
  const {instrument}=await import('./driver.mjs');
  assert.equal(content,instrument(platform,original));
  hashes.fixture=digest(content);
}
const files=appFiles(!!copy);
for(const [file,data] of Object.entries(files)){
  hashes[file]=digest(data);
  writeFileSync(join(app,file),data);
}
for(const file of ['packages/renderer/src/document.mjs','crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs',
  'crates/spinon-ffi/src/runtime_gpu/ffi/controls/input.rs']){
  hashes[file]=digest(readFileSync(join(source,file)));
  assert.equal(hashes[file],digest(readFileSync(join(base,file))));
}
const args=['build','--project',app,'--platform',platform,'--bundler',bundler,'--out',out,'--json'];
const {data}=JSON.parse(execFileSync(process.execPath,[join(source,'packages/cli/src/main.mjs'),...args],
  {cwd:source,encoding:'utf8',stdio:['ignore','pipe','inherit']}));
for(const file of data.files){
  const buf=readFileSync(join(out,file.name));
  assert.equal(digest(buf),file.sha256);
  assert.equal(buf.length,file.bytes);
}
const code=platform==='ios'?readFileSync(join(out,'Spinon.app/Spinon')):
  execFileSync('unzip',['-p',join(out,'Spinon.apk'),'classes*.dex'],{maxBuffer:32*1024*1024});
for(const token of ['ime-step','checkComposition'])assert.equal(code.includes(token),!!copy);
hashes.binary=digest(code);
writeFileSync(join(dest,'build.json'),JSON.stringify({platform,bundler,files:data.files,hashes},null,2)+'\n',{flag:'wx'});
console.log(platform,bundler,copy?'편집기 구동':'일반 입력','빌드 확인');
