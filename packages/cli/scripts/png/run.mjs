import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createServer} from 'node:http';
import {once} from 'node:events';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {setTimeout as sleep} from 'node:timers/promises';
import {browser,mobile} from '../record-host.mjs';
import {adb} from '../../src/common.mjs';
import {digest} from '../../src/graph-files.mjs';
import {picture} from './input.mjs';

const [path,bundler,platform,id,socket]=process.argv.slice(2);
assert.ok(path&&['vite','rspack'].includes(bundler)&&['web','android','ios'].includes(platform));
if(platform==='android')assert.match(id,/^emulator-\d+$/);
if(platform==='ios')assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET);
const root=resolve(path),project=join(root,'project'),out=join(root,'build');
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const input=file=>readFileSync(new URL(file,import.meta.url),'utf8');
const save=(name,data)=>writeFileSync(join(root,name+'.json'),JSON.stringify(data,null,2)+'\n');
mkdirSync(root,{mode:0o700});
mkdirSync(project);
const blue=picture(48,32,[19,60,125]),green=picture(72,48,[10,123,86,255]),
  orange=picture(60,36,[226,95,25]);
const requests=[],finished=[];
let count=0,slow,fast;
const server=createServer((req,res)=>{
  const url=req.url;
  const record={path:url,method:req.method,authorized:Boolean(req.headers.authorization||req.headers.cookie)};
  requests.push(record);
  res.on('finish',()=>finished.push(url));
  res.setHeader('Access-Control-Allow-Origin','*');
  res.setHeader('Access-Control-Expose-Headers','Age,Vary');
  res.setHeader('Content-Type','image/png');
  res.setHeader('Cache-Control','public, max-age=120, immutable');
  function release(){
    if(!slow||!fast)return;
    fast.end(green);
    setTimeout(()=>slow.end(blue),250);
  }
  if(url==='/a.png')res.end(++count===1?blue:orange);
  else if(url==='/slow.png'){slow=res;release();}
  else if(url==='/b.png'){fast=res;release();}
  else if(url==='/broken.png')res.end(picture(8,8,[123,0,0],{broken:true}));
  else if(url==='/filter.png')res.end(picture(8,8,[123,0,0],{filter:5}));
  else if(url==='/short.png')res.end(picture(8,8,[123,0,0],{extraRows:-1}));
  else if(url==='/long.png')res.end(picture(8,8,[123,0,0],{extraRows:1}));
  else if(url==='/redirect.png')res.writeHead(302,{Location:'/forbidden.png'}).end();
  else if(url==='/oversized.png')res.end(Buffer.alloc(262145));
  else res.writeHead(404).end();
});
server.listen(0,'127.0.0.1');
await once(server,'listening');
const origin='http://127.0.0.1:'+server.address().port;
const spec='tcp:'+server.address().port;
const reverse=(...args)=>execFileSync(adb,['-s',id,'reverse',...args],{encoding:'utf8'});
let host,forwarded=false;
try{
  if(platform==='android'){reverse('--no-rebind',spec,spec);forwarded=true;}
  const source=input('App.jsx').replace('ORIGIN',origin),css=input('App.css');
  writeFileSync(join(project,'App.jsx'),source);
  writeFileSync(join(project,'App.css'),css);
  writeFileSync(join(project,'spinon.json'),JSON.stringify({
    schemaVersion:1,entry:'App.jsx',renderer:'document',networkOrigin:origin}));
  execFileSync(process.execPath,[cli,'build','--platform',platform,'--bundler',bundler,
    '--project',project,'--out',out,'--json'],{stdio:['ignore','pipe','inherit']});
  const load=file=>readFileSync(join(out,file));
  const web=platform==='web';
  host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  const device=await host.start();
  save('build',{platform,bundler,device,origin,entry:digest(source),css:digest(css),
    bundle:digest(load(web?'app.js':platform==='android'?'Spinon.apk':'Spinon.app/Spinon')),
    inputs:[blue,green,orange].map(bytes=>digest(bytes))});
  const stages=['준비','처음','재사용','교체','오류 복구','다시 받기'];
  for(const [stage,label] of stages.entries()){
    let rows,button;
    try{
      for(let j=0;j<14;j++){
        await sleep(380);
        rows=host.observe('원격 그림');
        button=rows.find(r=>r.label==='다음'&&(web?r.tag==='button':r.role?.endsWith('Button')));
        const failure=rows.find(r=>r.label?.startsWith('실패 '));
        assert.ok(!failure,failure?.label);
        if(button&&rows.some(r=>r.label===label)&&button.enabled===(stage<5))break;
      }
      assert.ok(button&&rows.some(r=>r.label===label),label);
      assert.equal(button.enabled,stage<5);
      console.log(platform,label,requests.map(r=>r.path).join(' '));
    }finally{
      save('stage-'+stage,{rows,requests,finished});
      host.capture(join(root,'stage-'+stage+'.png'));
    }
    if(stage<5){
      const {x,y,width,height}=button.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
  }
}finally{
  try{host?.close();}
  finally{
    server.closeAllConnections();
    server.close();
    if(forwarded)reverse('--remove',spec);
  }
}
