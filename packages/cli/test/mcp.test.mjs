import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js';
import { publish } from '../src/session.mjs';

const main = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const server = fileURLToPath(new URL('../src/mcp.mjs',import.meta.url));
const cli = (...args) => JSON.parse(execFileSync(process.execPath,[main,...args,'--json'],{encoding:'utf8'}));
const request = async (client,name,args={}) => {
  const r = await client.callTool({name,arguments:args});
  assert.ok(!r.isError,JSON.stringify(r.content));
  assert.deepEqual(r.structuredContent,JSON.parse(r.content[0].text));
  return r.structuredContent;
};
const resource = async (client,name) => {
  const r = await client.readResource({uri:'spinon://local/'+name});
  return JSON.parse(r.contents[0].text);
};

async function connect(directory) {
  const client = new Client({name:'spinon-contract-test',version:'0.1.0'});
  const env = Object.fromEntries(['TMPDIR','JAVA_HOME','PATH','SPINON_SIM_DEVICE_SET','SPINON_V8_DIR',
    'ANDROID_HOME','ANDROID_SDK_ROOT','RUSTUP_TOOLCHAIN','CARGO_HOME'].filter(k=>process.env[k]).map(k=>[k,process.env[k]]));
  const transport = new StdioClientTransport({command:process.execPath,args:[server,directory],env});
  await client.connect(transport);
  assert.deepEqual(client.getServerVersion(),{name:'spinon',version:'0.1.0'});
  assert.equal(client.getServerCapabilities().prompts,undefined);
  return client;
}

test('프로토콜 협상, 표준 입력 종료, 프로젝트 설정 경계', t=>{
  const base=realpathSync(mkdtempSync(join(tmpdir(),'spinon-mcp-input-')));
  t.after(()=>rmSync(base,{recursive:true,force:true}));
  const dir=join(base,'one');
  cli('create',dir);
  const protocolVersion='2025-11-25';
  const input=JSON.stringify({jsonrpc:'2.0',id:1,method:'initialize',
    params:{protocolVersion,capabilities:{},clientInfo:{name:'spinon',version:'0.1.0'}}})+'\n';
  const execute=(...args)=>spawnSync(process.execPath,[server,...args],{input,encoding:'utf8',timeout:5000});
  const ok=execute(dir);
  assert.equal(ok.status,0);
  assert.equal(ok.stderr,'');
  assert.equal(JSON.parse(ok.stdout).result.protocolVersion,protocolVersion);
  assert.equal(execute(dir,dir).status,2);
  const config=join(dir,'spinon.json');
  rmSync(config);
  const outside=join(base,'outside');
  writeFileSync(outside,'{"schemaVersion":1,"entry":"App.jsx"}');
  symlinkSync(outside,config);
  const rejected=execute(dir);
  assert.equal(rejected.status,3);
  assert.equal(rejected.stdout,'');
  rmSync(config);
  writeFileSync(config,' '.repeat(65536)+'{"schemaVersion":1,"entry":"App.jsx"}');
  assert.equal(execute(dir).status,3);
});

test('stdio의 프로젝트 경계·결과·수명과 허용하지 않는 동작', async t=>{
  const base=realpathSync(mkdtempSync(join(tmpdir(),'spinon-mcp-case-')));
  t.after(()=>rmSync(base,{recursive:true,force:true}));
  const a=join(base,'one'), b=join(base,'two');
  cli('create',a);
  cli('create',b);
  const client=await connect(a);
  t.after(()=>client.close());
  const tools=(await client.listTools()).tools;
  assert.deepEqual(tools.map(t=>t.name).sort(),
    ['get_diagnostics','get_logs','get_profile','inspect_node','inspect_selected','inspect_tree','list_devices','list_sessions']);
  assert.ok(tools.every(t=>t.annotations.readOnlyHint && !t.annotations.destructiveHint));
  assert.deepEqual((await client.listResources()).resources.map(t=>t.name).sort(),
    ['builds','devices','project','sessions']);
  assert.equal((await resource(client,'project')).data.entry,'App.jsx');
  assert.ok(!JSON.stringify(await resource(client,'project')).includes(base));
  assert.deepEqual(await request(client,'list_devices',{platform:'web'}),cli('devices','--platform','web'));
  assert.deepEqual(await request(client,'get_diagnostics',{platform:'web'}),cli('doctor','--platform','web'));
  let session, foreign;
  const target={platform:'web',id:'local'};
  const owned=publish(target,'web',e=>{session=e.session;},a);
  const other=publish(target,'web',e=>{foreign=e.session;},b);
  t.after(()=>{owned.close();other.close();});
  const report={finishedAt:'2026-12-28T00:00:00Z',buildMs:10,files:[{bytes:20,sha256:'x'}]};
  for (const s of [owned,other]) {
    s.build(report);
    s.frame({node:1,value:98});
  }
  assert.deepEqual(await resource(client,'sessions'),cli('sessions','--project',a));
  assert.equal((await resource(client,'builds')).data.profiles.length,1);
  const args={session,revision:'1',node:'1'};
  const r=await request(client,'inspect_node',args);
  assert.deepEqual(r,cli('inspect','node','1','--session',session,'--revision','1'));
  const style=await request(client,'inspect_node',{...args,styles:true});
  assert.deepEqual(style,cli('inspect','node','1','--session',session,'--revision','1','--styles'));
  assert.equal(style.data.nodes[0].resolvedStyle,null);
  assert.deepEqual(r,await request(client,'inspect_node',{...args,styles:false}));
  const bad=async(name,args)=>assert.equal((await client.callTool({name,arguments:args})).isError,true);
  await bad('inspect_node',{...args,styles:'true'});
  await bad('inspect_tree',{session,revision:'1',styles:true});
  await bad('get_logs',{session:foreign});
  await bad('get_logs',{session,limit:101});
  await bad('get_logs',{session,project:b});
  await bad('inspect_node',{...args,node:'2'});
  await bad('inspect_node',{...args,script:'1+1'});
  await bad('inspect_node',{...args,device:'other'});
  await assert.rejects(client.readResource({uri:'file:///nonexistent'}));
  owned.build(report);
  await bad('inspect_node',args);
  owned.frame({node:1,value:0});
  await bad('inspect_node',args);
  assert.equal((await request(client,'inspect_node',{...args,revision:'2'})).data.nodes[0].value,0);
  owned.close();
  await bad('get_profile',{session});
  assert.equal((await resource(client,'sessions')).data.sessions.length,0);
});

// 실제 dev 세션은 별도 실행한다. 기본 단위 검사에서 가상 기기를 부팅하지 않는다.
if (process.env.SPINON_COMPARE_PROJECT) test('세 대상의 CLI와 로컬 MCP 응답 전체 대조',async t=>{
  const dir=realpathSync(process.env.SPINON_COMPARE_PROJECT);
  const client=await connect(dir);
  t.after(()=>client.close());
  const list=cli('sessions','--project',dir);
  assert.deepEqual(list,await resource(client,'sessions'));
  assert.deepEqual(list,await request(client,'list_sessions'));
  assert.deepEqual(list.data.sessions.map(s=>s.platform).sort(),['android','ios','web']);
  assert.deepEqual(cli('devices'),await resource(client,'devices'));
  assert.deepEqual(cli('doctor'),await request(client,'get_diagnostics'));
  for(const s of list.data.sessions) {
    const session=s.session,revision=String(s.revision),args={session,revision};
    const tree=await request(client,'inspect_tree',args);
    assert.deepEqual(tree,cli('inspect','tree','--session',session,'--revision',revision));
    const node=String(tree.data.nodes[0].node);
    assert.deepEqual(await request(client,'inspect_node',{...args,node}),tree);
    assert.deepEqual(await request(client,'get_logs',{session,limit:10}),cli('logs','--session',session,'--limit','10'));
    assert.deepEqual(await request(client,'get_profile',{session}),cli('profile','--session',session));
    if (s.revision > 1) {
      const stale=await client.callTool({name:'inspect_tree',arguments:{session,revision:String(s.revision-1)}});
      assert.ok(stale.isError);
      assert.equal(stale.structuredContent.error.code,'STALE');
    }
    console.log(s.platform, 'revision',revision,'value',tree.data.nodes[0].value,'tree node logs profile ok');
  }
});

test('문서 예제를 만든 프로젝트의 MCP 리소스는 문서 호스트를 보고한다', async t => {
  const base=mkdtempSync(join(tmpdir(),'spinon-mcp-doc-'));
  t.after(()=>rmSync(base,{recursive:true,force:true}));
  const dir=join(base,'project');
  cli('create',dir,'--renderer','document');
  const client=await connect(dir);
  try {
    assert.equal((await resource(client,'project')).data.host,'document');
  } finally { await client.close(); }
});

if (process.env.SPINON_DOCUMENT_PROJECT) test('실행 중인 문서 앱의 CLI와 MCP 조사 결과 대조',async t=>{
  const dir = realpathSync(process.env.SPINON_DOCUMENT_PROJECT);
  const client = await connect(dir);
  t.after(()=>client.close());
  const list = await request(client,'list_sessions');
  assert.equal(list.data.sessions.length,1);
  const current = list.data.sessions[0];
  const args = {session:current.session, revision:String(current.revision)};
  const options = ['--session',args.session,'--revision',args.revision];
  const tree = await request(client,'inspect_tree',args);
  assert.deepEqual(tree,cli('inspect','tree',...options));
  assert.ok(tree.data.nodes.length > 1);
  const button = tree.data.nodes.findLast(n=>n.tag==='button');
  const node = String(button.node);
  const single = await request(client,'inspect_node',{...args,node});
  assert.deepEqual(single,cli('inspect','node',node,...options));
  assert.deepEqual(single.data.nodes,[button]);
  if(tree.data.sceneKey){
    const logs=await request(client,'get_logs',{session:args.session,limit:100});
    assert.deepEqual(logs,cli('logs','--session',args.session,'--limit','100'));
    const event=logs.data.events.find(e=>e.type==='document-frame'&&e.revision===current.revision);
    assert.equal(event.frame,tree.data.frame);
    assert.deepEqual(event.sceneKey,tree.data.sceneKey);
    assert.deepEqual(single.data.sceneKey,tree.data.sceneKey);
    if (tree.data.scheduler) {
      assert.deepEqual(single.data.scheduler,tree.data.scheduler);
      assert.equal(Object.hasOwn(event,'scheduler'),false);
    }
  }
  for (const bad of [{revision:String(current.revision+1)},{node:'999999999999'}]) {
    const result = await client.callTool({name:'inspect_node',arguments:{...args,node,...bad}});
    assert.equal(result.structuredContent.error.code,'STALE');
  }
  console.log(current.platform,args.revision,tree.data.nodes.length,'nodes',node,'CLI MCP STALE ok');
});
