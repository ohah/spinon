import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const [destination,android,ios,work,derived,spinAndroid,spinIOS]=process.argv.slice(2);
assert.ok(spinIOS&&process.env.SPINON_SIM_DEVICE_SET&&process.env.IDB_SOCKET);
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[a-f0-9-]{36}$/i);
const collector=fileURLToPath(new URL('../counter/collect.mjs',import.meta.url));
const root=resolve(destination);
mkdirSync(root,{mode:0o700});
const variants=['views','fabric','lynx','spinon'];
for(let round=1;round<=3;round++){
  for(const platform of ['android','ios']){
    const apple=platform==='ios';
    const folder=join(root,String(round),platform);
    mkdirSync(folder,{recursive:true,mode:0o700});
    for(const name of variants){
      const product=name==='spinon'?(apple?spinIOS:spinAndroid):
        apple?join(derived,'Build/Products/Release-iphonesimulator'):join(work,'android');
      console.log(round,platform,name,new Date().toISOString());
      execFileSync(process.execPath,[collector,platform,apple?ios:android,name,product,join(folder,name),'--expanded'],
        {stdio:'inherit',timeout:180000});
    }
  }
  variants.push(variants.shift());
}
