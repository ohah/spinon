import assert from 'node:assert/strict';
import { spawn,spawnSync } from 'node:child_process';
import { browserSession } from './browser-session.mjs';
import { once } from 'node:events';
import { mkdirSync,writeFileSync } from 'node:fs';
import { join,resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js';
import * as structuralRules from './structural-rules.mjs';
import { mobileInput } from './record-host.mjs';

const [output,android,ios,socket,bundler='vite',option]=process.argv.slice(2);
const structural=option==='--structural';
const inherited=option==='--inherited';
const media=option==='--media';
const baseline=option==='--styles-before';
const styles=baseline || option==='--styles';
assert.ok(inherited || media || styles || structural || !option);
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i);
assert.ok(output && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
const root=resolve(output);
mkdirSync(root,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const server=fileURLToPath(new URL('../src/mcp.mjs',import.meta.url));
const app=join(root,'project');
mkdirSync(app);
writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'}));
writeFileSync(join(app,'App.jsx'),[
  'export default function App(){',
  inherited?'  return <div id="frame"><div className="panel">':'  return <div className="panel">',
  '    <p className="lead">선택 도구</p>',
  '    <p id="target" className="title">조사 대상</p>',
  ...(structural?['    <span>끝</span>']:[]),
  inherited?'  </div></div>':'  </div>',
  '}',
].join('\n'));
const before=structural ? structuralRules.before : styles ? [
  'body { margin: 0; }',
  '.panel { padding: 28px; font-size: 20px; color: #335577; }',
  'p { margin: 0; line-height: 32px; }',
  '.title { display: block; box-sizing: border-box; width: 240px; height: 80px;',
  '  position: relative; z-index: 2; visibility: visible; pointer-events: auto;',
  '  overflow: hidden; padding: 4px 12px 8px 16px; margin: 4px 12px 8px -4px;',
  '  border: 8px solid #112244; background-color: #d0e0f0; opacity: 0.75;',
  '  cursor: pointer; isolation: isolate; font-weight: 700; font-style: italic;',
  '  text-align: center; text-transform: uppercase; text-overflow: ellipsis; word-break: break-all;',
  '  overflow-wrap: anywhere; white-space: pre; text-decoration-style: dashed;',
  '  flex-direction: column; flex-wrap: wrap; object-fit: contain; border-style: solid dashed dotted solid; }',
].join('\n')+'\n' : media ? [
  'body { margin: 0; }',
  '.panel { padding: 28px; }',
  'p { margin: 0; line-height: 48px; color: #335577; font-size: 20px; }',
  '@media (min-width: 700px) {',
  '  .title { color: #006699; }',
  '  .lead { color: #111111; }',
  '  @media (min-height: 120px) { .title { font-size: 30px; } }',
  '}',
  '@media (max-width: 699px) {',
  '  .title { color: #0088aa; }',
  '  .lead { color: #222222; }',
  '  @media (max-height: 4096px) { .title { font-size: 26px; } }',
  '}',
  '@media (max-height: 10px) { #target { color: #ff0000 !important; } }',
].join('\n')+'\n' : inherited ? [
  'body { margin: 0; }',
  '#frame { color: #006699 !important; font-size: 20px; }',
  '.panel { padding: 28px; font-size: 30px; }',
  'p { margin: 0; line-height: 48px; }',
  '.lead { color: #335577; font-size: 20px; }',
].join('\n')+'\n' : [
  'body { margin: 0; }',
  '.panel { padding: 28px; }',
  'p { margin: 0; line-height: 48px; }',
  '.panel .title { color: #335577; }',
  'div.panel > p.title { color: #442266; }',
  '.lead + .title { color: #224455; }',
  '.lead ~ p.title:last-child { color: #663311; }',
  'div > p[id=target]:nth-child(2) { color: #112266; }',
  ':is(#missing, .title) { color: #006699; }',
  ':where(#target) { color: #999999; }',
  'p:not(.lead) { color: #0088aa !important; }',
  '#missing > p.title { color: #aabbcc; }',
  'div.panel > .title { font-size: 28px; }',
  '.lead ~ .title { font-size: 25px; }',
  'div.panel .title { font-size: 30px; }',
].join('\n')+'\n';
const after=structural ? structuralRules.after : styles ? before.replace('border-box','content-box').replace('240px','176px').replace('80px','64px')
  .replace('4px 12px 8px -4px','8px 16px').replace('4px 12px 8px 16px','4px')
  .replace('0.75','1').replace('20px','24px')+
  '.title { cursor: auto; isolation: auto; font-weight: 400; font-style: normal; text-align: start; text-transform: none;\n'+
  '  text-overflow: clip; word-break: normal; overflow-wrap: normal; white-space: normal; text-decoration-style: solid;\n'+
  '  flex-direction: row; flex-wrap: nowrap; object-fit: cover; border-style: dotted solid; }\n' : media ? before.replace('700px','100px').replace('699px','99px') :
  inherited ? before+'.panel { color: #0088aa; }\n.title { font-size: 26px; }\n' : before.replace(' !important','');
writeFileSync(join(root,'before.css'),before);
writeFileSync(join(root,'after.css'),after);
const {PATH,HOME,USER,TMPDIR}=process.env;
const options={env:{PATH,HOME,USER,TMPDIR},timeout:20000,encoding:'utf8',stdio:'pipe'};
const script=join(app,'App.css');
const save=(name,value)=>writeFileSync(join(root,name+'.json'),JSON.stringify(value,null,2)+'\n');

for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const web=platform==='web';
  const flags=['--project',app,'--platform',platform,...(web?[]:['--device',id])];
  writeFileSync(script,before);
  const log=[];
  const child=spawn(process.execPath,[cli,'dev',...flags,'--pick','--bundler',bundler,'--json'],{stdio:['ignore','pipe','pipe']});
  let failure,signal;
  const exit=once(child,'exit').catch(error=>{failure=error;});
  child.stderr.resume();
  createInterface({input:child.stdout}).on('line',line=>{
    try {
      const data=JSON.parse(line).data;
      if(data)log.push(data);
    }catch(error){failure=error;}
  });
  const client=new Client({name:'spinon-declarations',version:'0.1.0'});
  async function until(label,fn,timeout=30000){
    const end=Date.now()+timeout;
    do {
      signal?.throwIfAborted();
      if(failure)throw failure;
      const value=fn();
      if (value) return value;
      if (child.exitCode!==null||child.signalCode!==null) break;
      await sleep(260,undefined,{signal});
    } while (Date.now()<end);
    assert.fail(platform+' '+label+' '+log.slice(-6).map(item=>item.type).join(','));
  }
  const ready=()=>until('ready',()=>log.find(e=>e.type==='ready'),900000);
  async function stop(){
    if (child.exitCode===null && !child.signalCode) child.kill('SIGINT');
    await exit;
  }
  if(web){
    let session;
    await browserSession('spinon-rules',async interrupt=>{
      signal=interrupt;
      const info=await ready();
      session=info.session;
      return ['open',info.url];
    },async agent=>{
      await agent('wait','#target');
      await observe(session,null,agent);
    },[stop,()=>client.close()],undefined,{timeout:options.timeout});
  }else{
    try {
      const {app:appId,session}=await ready();
      await observe(session,mobileInput(platform,appId,id,socket));
    } finally {
      await Promise.all([stop(),client.close()]);
    }
  }

  async function observe(session,host,agent){
    const inspect=(kind,...extra)=>{
      const result=spawnSync(process.execPath,[cli,'inspect',kind,...flags,'--session',session,...extra,'--json'],options);
      const data=JSON.parse(result.stdout||result.stderr);
      if (!data.ok) assert.equal(data.error.code,'STALE');
      return data;
    };
    await client.connect(new StdioClientTransport({command:process.execPath,args:[server,app],env:options.env}),{signal});
    const call=async (revision,node)=>{
      const result=await client.callTool({name:node?'inspect_node':'inspect_selected',
        arguments:{session,revision:String(revision),...(styles&&{styles:true}),...(node&&{node:String(node)})}},undefined,{signal});
      assert.deepEqual(result.structuredContent,JSON.parse(result.content[0].text));
      return result.structuredContent;
    };
    let previous;
    for (const generation of [1,2]) {
      const name=platform+'-'+generation;
      if (generation===2) writeFileSync(script,after);
      await until('scene',()=>{
        const data=inspect('tree').data;
        return data?.generation===generation && !data.selected;
      });
      if (previous) {
        assert.equal(inspect('selected','--revision',String(previous)).error.code,'STALE');
        assert.equal((await call(previous)).error.code,'STALE');
      }
      if (web) await agent('click','#target');
      else {
        const {frame}=await until('label',()=>host.observe('조사 대상').find(r=>r.label==='조사 대상'));
        const {x,y,width,height}=frame;
        host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
      }
      const data=await until('pick',()=>inspect('selected').data);
      const mcp=await call(data.revision);
      if(styles){
        const revision=String(data.revision);
        const flags=['--styles','--revision',revision];
        const id=data.nodes[0].node;
        const selected=inspect('selected',...flags).data;
        const item=inspect('node',String(id),...flags).data;
        const single=await call(data.revision,id);
        assert.ok(!Object.hasOwn(data.nodes[0],'resolvedStyle'));
        assert.deepEqual(item,selected);
        assert.deepEqual(mcp.data,selected);
        assert.deepEqual(single.data,item);
        const [picked]=selected.nodes;
        const oracle=web?JSON.parse(await agent('eval',`(()=>{
          const style=getComputedStyle(document.querySelector('#target'));
          const names=['display','box-sizing','width','height','font-size','position','visibility','pointer-events',
            'color','background-color','opacity','z-index','overflow','overflow-x','overflow-y','margin','padding','border-width'];
          for(const side of ['top','right','bottom','left'])names.push('margin-'+side,'padding-'+side,'border-'+side+'-width');
          names.push('cursor','isolation','direction','writing-mode','text-align','text-transform','text-overflow',
            'word-break','line-break','overflow-wrap','white-space-collapse','text-wrap-mode','text-decoration-style',
            'font-style','font-weight','flex-direction','flex-wrap','object-fit','border-style',
            'border-top-style','border-right-style','border-bottom-style','border-left-style');
          return Object.fromEntries(names.map(key=>[key,style.getPropertyValue(key)]));
        })()`)):null;
        save(name,{platform,bundler,generation,node:picked,mcp:single.data.nodes[0],oracle,stale:!!previous});
        if (web) await agent('screenshot',join(root,name+'.png'));
        else host.capture(join(root,name+'.png'));
        assert.equal(selected.generation,generation);
        assert.equal(picked.tag,'p');
        assert.doesNotMatch(JSON.stringify(picked),/target|missing|\.title|조사 대상|ruleMatch/);
        if(web)assert.deepEqual(picked.resolvedStyle,baseline?Object.fromEntries(Object.keys(picked.resolvedStyle).map(key=>[key,oracle[key]])):oracle);
        assert.equal(Object.keys(picked.resolvedStyle).length,baseline?30:53);
        previous=data.revision;
        console.log(platform,generation,picked.resolvedStyle?.width,picked.resolvedStyle?.height);
        continue;
      }
      const [node]=data.nodes;
      const oracle=web?JSON.parse(await agent('eval',`(()=>{
        const e=document.querySelector('#target'),style=getComputedStyle(e);
        const css=Array.from(document.styleSheets[0].cssRules);
        const check=css.some(r=>r instanceof CSSMediaRule)?
          {wide:matchMedia(css[3].conditionText).matches,narrow:matchMedia(css[4].conditionText).matches,width:innerWidth}:
          {matched:css.map((r,i)=>e.matches(r.selectorText)?i+1:0).filter(Boolean)};
        return {...check,color:style.color,fontSize:style.fontSize};
      })()`)):null;
      save(name,{platform,bundler,generation,node,mcp:mcp.data?.nodes[0],oracle,stale:!!previous});
      if (web) await agent('screenshot',join(root,name+'.png'));
      else host.capture(join(root,name+'.png'));
      assert.deepEqual(mcp.data,data);
      assert.equal(data.generation,generation);
      assert.deepEqual(node.location,{file:'App.jsx',line:4,column:5});
      assert.doesNotMatch(JSON.stringify(node),/target|missing|\.title|#0088aa|ruleMatch/);
      const first=generation===1;
      if (structural) {
        structuralRules.verify({platform,bundler,generation,node,mcp:mcp.data.nodes[0],oracle,stale:!!previous});
        previous=data.revision;
        console.log(platform,generation,node.declarations.length);
        continue;
      }
      if (media) {
        const width=data.viewport[0];
        assert.equal(width>=700,web);
        assert.ok(width>=100);
        const wide=width>=(first?700:100);
        const color=wide?[0,102,153,255]:[0,136,170,255];
        const font=wide?30:26;
        assert.equal(node.computed.fontSize,font);
        assert.deepEqual(node.computed.color.map(x=>Math.round(x*255)),color);
        if (web) assert.deepEqual(oracle,{wide,narrow:!wide,width,color:'rgb('+color.slice(0,3).join(', ')+')',fontSize:font+'px'});
        const branch=active=>active?['winner','unmatched','winner']:['inactive','inactive','inactive'];
        assert.deepEqual(node.declarations?.map(r=>r.status),['overridden','overridden',...branch(wide),...branch(!wide),'inactive']);
        assert.deepEqual(node.declarations.map(r=>r.line),[3,3,5,6,7,10,11,12,14]);
        save(name,{platform,bundler,generation,width,node,mcp:mcp.data.nodes[0],oracle,stale:!!previous});
        previous=data.revision;
        console.log(platform,generation,width,font);
        continue;
      }
      if (inherited) {
        const tree=inspect('tree','--revision',String(data.revision)).data.nodes;
        assert.doesNotMatch(JSON.stringify(tree),/ruleMatch|#006699|\.panel/);
        const parent=tree.find(n=>n.node===node.parent);
        const outer=tree.find(n=>n.node===parent.parent);
        assert.equal(parent.tag,'div');
        assert.equal(outer.tag,'div');
        assert.deepEqual(tree.filter(n=>n.inherited),[node]);
        assert.equal(node.computed.fontSize,first?30:26);
        const color=first?[0,102,153,255]:[0,136,170,255];
        assert.deepEqual(node.computed.color.map(x=>Math.round(x*255)),color);
        if (web) assert.deepEqual(oracle,{matched:first?[4]:[4,7],
          color:'rgb('+color.slice(0,3).join(', ')+')',fontSize:first?'30px':'26px'});
        const items=node.inherited?.map(({property,line,from,depth,important})=>[property,line,from,depth,important]);
        assert.deepEqual(items,first?
          [['font-size',3,parent.node,1,false],['color',2,outer.node,2,true]]:
          [['color',6,parent.node,1,false]]);
        assert.deepEqual((node.declarations??[]).filter(d=>d.status==='winner').map(d=>d.line),first?[]:[7]);
        save(name,{platform,bundler,generation,node,parent,outer,mcp:mcp.data.nodes[0],oracle,stale:!!previous});
        previous=data.revision;
        console.log(platform,generation,items.length);
        continue;
      }
      assert.equal(node.computed.fontSize,30);
      const color=first?[0,136,170,255]:[0,102,153,255];
      assert.deepEqual(node.computed.color.map(x=>Math.round(x*255)),color);
      if (web) assert.deepEqual(oracle,{matched:[3,4,5,6,7,8,9,10,11,13,14,15],
        color:'rgb('+color.slice(0,3).join(', ')+')',fontSize:'30px'});
      assert.deepEqual(node.declarations?.map(r=>[r.line,r.reason??r.status]),[
        ...[4,5,6,7,8,9,10,11].map(n=>[n,n===(first?11:9)?'winner':first?'importance':'specificity']),
        [12,'unmatched'],[13,'order'],[14,'specificity'],[15,'winner'],
      ]);
      previous=data.revision;
      console.log(platform,generation,node.declarations.length);
    }
  }
}
