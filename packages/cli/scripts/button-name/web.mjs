import {browser as openBrowser} from '../record-host.mjs';
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {resolve,join} from 'node:path';

const [build,directory]=process.argv.slice(2);
const out=resolve(directory);
mkdirSync(out,{mode:0o700});
const page=await openBrowser(file=>readFileSync(join(build,file)));
const agent=async(...args)=>(await page.action(...args)).trim();
const labels=['Continue',null,null,'Fallback','Space','','Named'];
try {
  await page.start();
  const info=await agent('eval','({browser:navigator.userAgent,scale:devicePixelRatio,viewport:[innerWidth,innerHeight],locale:navigator.language,dark:matchMedia("(prefers-color-scheme:dark)").matches})');
  writeFileSync(join(out,'browser.json'),info+'\n');
  for(const [i,name] of labels.entries()){
    const label='단계 '+i+' 호출 '+Number(i!==0);
    await agent('wait','--fn','document.body.innerText.includes("'+label+'")');
    const tree=await agent('snapshot');
    writeFileSync(join(out,i+'.txt'),tree+'\n');
    await agent('screenshot',join(out,i+'.png'));
    const names=Array.from(tree.matchAll(/- button(?: "([^"]*)")?/g),m=>m[1]??'');
    assert.deepEqual(names,name===null?[]:[name]);
    assert.ok(tree.includes(label)&&!tree.includes('[disabled]'));
    if(i===0){
      await agent('press','Tab');
      const focus=await agent('eval','[document.activeElement.localName,document.activeElement.getAttribute("aria-label"),document.activeElement.disabled]');
      writeFileSync(join(out,'focus.json'),focus+'\n');
      assert.deepEqual(JSON.parse(focus),['button','Continue',false]);
      await agent('press','Enter');
    }
    console.log(label,JSON.stringify(names));
  }
} finally {
  page.close();
}
