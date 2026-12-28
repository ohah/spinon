import assert from 'node:assert/strict';
import {execFile,execFileSync} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {once} from 'node:events';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {createServer} from 'node:http';
import {resolve,join} from 'node:path';
import {promisify} from 'node:util';

const [build,directory]=process.argv.slice(2);
const out=resolve(directory);
mkdirSync(out,{mode:0o700});
const html=readFileSync(join(build,'index.html')),js=readFileSync(join(build,'app.js'));
const server=createServer((req,res)=>{
  if(req.url==='/')res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'}).end(html);
  else if(req.url==='/app.js')res.writeHead(200,{'Content-Type':'text/javascript'}).end(js);
  else res.writeHead(404).end();
});
const id='button-'+randomUUID();
const {PATH,HOME,USER,TMPDIR}=process.env;
const opts={env:{PATH,HOME,USER,TMPDIR},encoding:'utf8',stdio:'pipe',timeout:25000};
const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
const agent=(...args)=>execFileSync(bin,['--session',id,...args],opts).trim();
const labels=['Continue',null,null,'Fallback','Space','','Named'];
try {
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  await promisify(execFile)(bin,['--session',id,'open','http://127.0.0.1:'+server.address().port+'/'],opts);
  const info=agent('eval','({browser:navigator.userAgent,scale:devicePixelRatio,viewport:[innerWidth,innerHeight],locale:navigator.language,dark:matchMedia("(prefers-color-scheme:dark)").matches})');
  writeFileSync(join(out,'browser.json'),info+'\n');
  for(const [i,name] of labels.entries()){
    const label='단계 '+i+' 호출 '+Number(i!==0);
    agent('wait','--fn','document.body.innerText.includes("'+label+'")');
    const tree=agent('snapshot');
    writeFileSync(join(out,i+'.txt'),tree+'\n');
    agent('screenshot',join(out,i+'.png'));
    const names=Array.from(tree.matchAll(/- button(?: "([^"]*)")?/g),m=>m[1]??'');
    assert.deepEqual(names,name===null?[]:[name]);
    assert.ok(tree.includes(label)&&!tree.includes('[disabled]'));
    if(i===0){
      agent('press','Tab');
      const focus=agent('eval','[document.activeElement.localName,document.activeElement.getAttribute("aria-label"),document.activeElement.disabled]');
      writeFileSync(join(out,'focus.json'),focus+'\n');
      assert.deepEqual(JSON.parse(focus),['button','Continue',false]);
      agent('press','Enter');
    }
    console.log(label,JSON.stringify(names));
  }
} finally {
  server.close();
  agent('close');
}
