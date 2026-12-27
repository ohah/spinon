import { execFile } from 'node:child_process';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { promisify } from 'node:util';
import assert from 'node:assert/strict';
import { bundle } from '../bundle.mjs';

const {code,report} = await bundle('web.jsx');
assert.ok(report.modules.includes('counter.jsx'));
const server=createServer((req,res)=>{
  if (req.url === '/app.js') {
    res.writeHead(200,{'content-type':'text/javascript'});
    res.end(code);
    return;
  }
  res.writeHead(200,{'content-type':'text/html; charset=utf-8'});
  res.end('<!doctype html><main id="app"></main><div id="outside">바깥</div><script src="/app.js"></script>');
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
    console.log(JSON.stringify({i,ua,sha256:report.sha256,values,names}));
  }
} finally {
  server.close();
  await run('close');
}
