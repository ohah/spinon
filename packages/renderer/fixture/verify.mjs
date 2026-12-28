import assert from 'node:assert/strict';
import { execFile, execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';

export async function verify(framework, bundle, expectedDetached) {
  const [bin, devices, simulator, emulator] = process.argv.slice(2);
  assert.ok(bin && devices && simulator && /^emulator-[0-9]+$/.test(emulator));
  const session = framework+'-'+randomUUID();
  const remote = '/data/local/tmp/' + session;
  const run = (cmd,...args) => execFileSync(cmd,args,{encoding:'utf8',timeout:30000,stdio:'pipe'}).trim();
  const adb = (...args) => run('adb','-s',emulator,...args);
  const browser = async (...args) => (await promisify(execFile)(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session',session,...args],{timeout:30000})).stdout.trim();
  const pages = new Map();
  const server = createServer((req,res)=>{
    if (!pages.has(req.url)) return res.writeHead(404).end();
    const type = req.url.endsWith('/') ? 'text/html' : 'text/javascript';
    res.writeHead(200,{'Content-Type':type+'; charset=utf-8'}).end(pages.get(req.url));
  });
  const temp = await mkdtemp(join(tmpdir(),'spinon-'+framework+'-'));
  let created = false;
  try {
    await new Promise((ok,fail)=>server.once('error',fail).listen(0,'127.0.0.1',ok));
    adb('shell','mkdir',remote);
    created = true;
    adb('push',join(bin,'android-session'),remote+'/runner');
    adb('shell','chmod','700',remote+'/runner');
    for (const mode of ['development','production']) {
      const path = '/'+mode+'/';
      pages.set(path,'<!doctype html><meta charset="utf-8"><main id="mount"></main><script src="./web.js"></script>');
      pages.set(path+'web.js',await bundle('web',mode));
      const mobile = await bundle('mobile',mode);
      await browser('open','http://127.0.0.1:'+server.address().port+path);
      await browser('wait','--fn','globalThis.trace?.length === 2');
      const tree = await browser('snapshot','-i');
      const button = tree.match(/button .*?\[ref=(e[0-9]+)\]/);
      assert.ok(button,tree);
      await browser('click','@'+button[1]);
      await browser('wait','--fn','document.querySelector("button").textContent === "확인 1"');
      const trace = JSON.parse(await browser('eval','globalThis.finish()'));
      assert.equal(trace.length,3);
      console.log(mode,await browser('eval','navigator.userAgent'));
      const detached = JSON.parse(await browser('eval','globalThis.detachedCalls'));
      assert.deepEqual(detached,expectedDetached);
      console.log('detachedCalls',JSON.stringify(detached));
      console.log(JSON.stringify(trace));
      const file = join(temp,mode+'.js');
      await writeFile(file,'globalThis.expected='+JSON.stringify(trace)+';\n'+mobile);
      adb('push',file,remote+'/case.js');
      for (const platform of ['ios','android']) {
        const result = platform==='ios' ? run('xcrun','simctl','--set',devices,'spawn',simulator,
          join(bin,'ios-session'),'--'+framework+'-document',file) :
          adb('shell',remote+'/runner','--'+framework+'-document',remote+'/case.js');
        assert.match(result,/document=ok rollback=ok tags=9 .*dispatch=ok removed=ok/);
        console.log(mode,platform,result);
      }
    }
  } finally {
    if (server.listening) await browser('close').catch(()=>{});
    server.close();
    if (created) adb('shell','rm','-r',remote);
    await rm(temp,{recursive:true,force:true});
  }
}
