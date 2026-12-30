// 새 디렉터리의 복사본에만 구동 코드를 쓴다.
import {cpSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {instrument} from './driver.mjs';

const source=fileURLToPath(new URL('../../../../',import.meta.url));
const copy=resolve(process.argv[2]);
mkdirSync(copy,{mode:0o700});
for(const name of ['packages','node_modules','package.json','bun.lock','Cargo.toml','Cargo.lock',
  'crates','native','tools','spikes','vendor','platforms','assets']){
  cpSync(join(source,name),join(copy,name),{recursive:true,verbatimSymlinks:true});
}
for(const [platform,name] of [['ios','ios.mm'],['android','SpinonActivity.java']]){
  const file='packages/cli/native/'+name;
  writeFileSync(join(copy,file),instrument(platform,readFileSync(join(source,file),'utf8')));
}
