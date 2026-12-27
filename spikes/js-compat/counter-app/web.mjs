import { execFile } from 'node:child_process';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { promisify } from 'node:util';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const load = file => readFileSync(resolve(process.argv[2], file));
const code = load('web.js');
const page = load('index.html');
const {web: report, mode} = JSON.parse(load('report.json'));
assert.equal(createHash('sha256').update(code).digest('hex'), report.sha256);
assert.ok(report.modules.includes('counter.jsx'));
const server=createServer((req,res)=>{
  if (req.url === '/web.js') {
    res.writeHead(200,{'content-type':'text/javascript'});
    res.end(code);
    return;
  }
  if (req.url !== '/') {
    res.writeHead(404);
    res.end();
    return;
  }
  res.writeHead(200,{'content-type':'text/html; charset=utf-8'});
  res.end(page);
});
const run = async (...args) => (await promisify(execFile)(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session','spinon-counter-'+process.pid,...args],{timeout:30000,encoding:'utf8'})).stdout.trim();
try {
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  await run('open','http://127.0.0.1:'+server.address().port+'/');
  const ua=await run('eval','navigator.userAgent');
  for (let i=1; i<=3; ++i) {
    if (i>1) await run('reload');
    const values=[], names=[];
    for (const action of ['initial','outside','button','button','button']) {
      const snapshot=await run('snapshot','-i');
      const ref=snapshot.match(/button .*?\[ref=(e\d+)\]/);
      assert.ok(ref,snapshot);
      if (action==='outside') await run('click','#outside');
      if (action==='button') await run('click','@'+ref[1]);
      values.push(await run('get','text','button'));
      const tree=await run('snapshot','-i');
      const buttons=[...tree.matchAll(/button "([^"]*)" \[ref=e\d+\]/g)];
      assert.equal(buttons.length,1,tree);
      names.push(buttons[0][1]);
    }
    assert.deepEqual(values,['0','0','1','2','3']);
    assert.deepEqual(names,values);
    console.log(JSON.stringify({i,mode,ua,sha256:report.sha256,values,names}));
  }
} finally {
  server.close();
  await run('close');
}
