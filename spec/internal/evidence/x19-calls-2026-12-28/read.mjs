import { createRequire } from 'node:module';
import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';

const require = createRequire(resolve('packages/cli/package.json'));
const { Client } = require('@modelcontextprotocol/sdk/client/index.js');
const { StdioClientTransport } = require('@modelcontextprotocol/sdk/client/stdio.js');
const out = process.env.H;
const stage = process.argv[2];
for (const target of ['web', 'android', 'ios']) {
  const project = join(out, target);
  const client = new Client({name:'spinon-source-test',version:'0.1.0'});
  const env = {TMPDIR:process.env.TMPDIR,PATH:process.env.PATH,HOME:process.env.HOME};
  await client.connect(new StdioClientTransport({command:process.execPath,args:[resolve('packages/cli/src/mcp.mjs'),project],env}));
  try {
    function cli(...args) {
      const r = spawnSync(process.execPath,[resolve('packages/cli/src/main.mjs'),'inspect',...args,'--project',project,'--json'],{encoding:'utf8',env});
      return JSON.parse(r.stdout);
    }
    const tree = cli('tree');
    assert.ok(tree.ok);
    const {session,revision,nodes} = tree.data;
    const args = {session,revision:String(revision)};
    const call = async (name, options) => {
      const result = await client.callTool({name,arguments:options});
      return result.structuredContent || JSON.parse(result.content[0].text);
    };
    const mcp = await call('inspect_tree',args);
    assert.deepEqual(mcp,tree);
    const item = cli('selected','--session',session,'--revision',args.revision);
    const selected = await call('inspect_selected',args);
    assert.deepEqual(item,selected);
    const report = {tree,mcp,item,selected};
    writeFileSync(join(out,target+'-'+stage+'.data'),JSON.stringify(report)+'\n');
    console.log(stage,target,revision,tree.data.selected,item.data?.nodes[0].location ?? item.error?.code);
    if (['before','reload'].includes(stage)) {
      assert.equal(item.error.code,'STALE');
    } else {
      assert.equal(item.data.nodes[0].tag,stage==='again'?'button':stage);
      assert.equal(item.data.nodes[0].node,tree.data.selected);
      const old = String(JSON.parse(readFileSync(join(out,target+'-before.data'))).tree.data.revision);
      const stale = await call('inspect_selected',{...args,revision:old});
      const outdated = cli('selected','--session',session,'--revision',old);
      assert.equal(stale.error.code,'STALE');
      assert.deepEqual(stale,outdated);
      Object.assign(report,{stale,outdated});
    }
    writeFileSync(join(out,target+'-'+stage+'.data'),JSON.stringify(report)+'\n');
  } finally { await client.close(); }
}
