import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { join,resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { mkdirSync,readFileSync,writeFileSync } from 'node:fs';
import { setTimeout as sleep } from 'node:timers/promises';
import { uploadServer } from './upload-server.mjs';
import { browser,mobile } from './record-host.mjs';
import { adb,sdk,simctl } from '../src/common.mjs';

const [dir,android,ios,socket,bundler='vite'] = process.argv.slice(2);
assert.ok(['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET);
const root=resolve(dir);
mkdirSync(root,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const app=join(root,'app');
const run=(...args)=>execFileSync(process.execPath,[cli,...args,'--json'],{stdio:['ignore','pipe','inherit']});
const reverse=(...args)=>execFileSync(adb,['-s',android,'reverse',...args],{encoding:'utf8'});
const save=(key,value)=>writeFileSync(join(root,key+'.json'),JSON.stringify(value,null,2)+'\n');
run('create',app,'--framework','vue');
const config=JSON.parse(readFileSync(join(app,'spinon.json')));
const logic=['byob-input.js','response-input.js','receive-input.js','send-input.js','network-input.js'].map(file=>readFileSync(new URL(file,import.meta.url),'utf8')).join('\n');
let requests=[], forbidden=0, aborted=0;
const pending=new Map();
const tails=['/first/fixed','/ack/fixed','/first/chunked','/ack/chunked',
  '/first/abort','/first/cancel','/first/broken','/ack/broken'];
let upload;
const server=createServer(async(req,res)=>{
  if (upload?.accept(req,res)) return;
  const body=[];
  for await (const bytes of req) body.push(bytes);
  requests.push({method:req.method,path:req.url,body:Buffer.concat(body).toString('hex'),
    cookie:Boolean(req.headers.cookie),auth:Boolean(req.headers.authorization)});
  res.setHeader('Access-Control-Allow-Origin','*');
  res.setHeader('Access-Control-Expose-Headers','x-label');
  if (req.url==='/hello') res.writeHead(200,{'Set-Cookie':'ignored=1','X-Label':'ok'}).end('스피논');
  else if (req.url==='/head') res.writeHead(200,{'Content-Length':'20'}).end();
  else if (req.url==='/post') res.end(Buffer.concat(body));
  else if (req.url==='/blob' || req.url==='/form') {
    const content=req.headers['content-type'];
    const data=Buffer.concat(body);
    const observation=requests.at(-1);
    if (req.url==='/form') {
      const parsed=await new Response(data,{headers:{'content-type':content}}).formData();
      const file=parsed.get('upload');
      observation.form={values:parsed.getAll('tag'),name:file.name,type:file.type,
        bytes:Buffer.from(await file.arrayBuffer()).toString('hex')};
    }
    res.writeHead(200,{'Content-Type':content}).end(data);
  }
  else if (req.url==='/missing') res.writeHead(404).end('없음');
  else if (req.url==='/empty') res.writeHead(204).end();
  else if (req.url==='/redirect') res.writeHead(302,{Location:'/forbidden'}).end();
  else if (req.url==='/broken') {
    // 헤더도 보내지 않고 닫으면 브라우저가 연결을 다시 시도할 수 있다.
    res.writeHead(200,{'Content-Length':'33'});
    res.write('x',()=>res.destroy());
  }
  else if (req.url.startsWith('/first/')) {
    const key=req.url.slice(7);
    const observation=requests.at(-1);
    assert.ok(!pending.has(key));
    const timer=setTimeout(()=>{observation.expired=true;res.destroy();},10000);
    pending.set(key,{res,observation});
    res.once('close',()=>{
      clearTimeout(timer);
      observation.closed=true;
      if (pending.get(key)?.res===res) pending.delete(key);
    });
    if (key==='fixed' || key==='broken') res.setHeader('Content-Length','6');
    res.write('AB');
  }
  else if (req.url.startsWith('/ack/')) {
    const key=req.url.slice(5), entry=pending.get(key);
    if (!entry || entry.res.writableEnded) {res.writeHead(409).end();return;}
    entry.observation.releasedBy=req.url;
    if (key==='broken') entry.res.destroy();
    else entry.res.end('CDEF');
    res.writeHead(204).end();
  }
  else if (req.url==='/unknown-size') {
    res.write(Buffer.alloc(1048576));
    res.end('x');
  }
  else if (req.url==='/oversize') res.end(Buffer.alloc(1048577));
  else if (req.url==='/batch') setTimeout(()=>res.writeHead(204).end(),150);
  else if (req.url==='/resume') setTimeout(()=>res.end('복귀'),1500);
  else if (req.url==='/wait') res.once('close',()=>aborted++);
  else if (req.url==='/end') res.end('끝');
  else res.writeHead(400).end();
});
const other=createServer((req,res)=>{ forbidden++;res.end(); });
async function listen(s) {
  s.listen(0,'127.0.0.1');
  await once(s,'listening');
  return 'http://127.0.0.1:'+s.address().port;
}
const forwards=[];
try {
  const origin=await listen(server), foreign=await listen(other);
  writeFileSync(join(app,'spinon.json'),JSON.stringify({...config,networkOrigin:origin}));
  for (const s of [server,other]) {
    const spec='tcp:'+s.address().port;
    reverse('--no-rebind',spec,spec);
    forwards.push(spec);
  }
  for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
    const web=platform==='web', out=join(root,platform);
    writeFileSync(join(app,'App.vue'),`<script setup>
import {ref} from 'vue'
const status=ref('대기 중'), details=ref('검사 전')
const origin='${origin}', foreign='${foreign}', mobile=${!web}
${logic}
</script>
<template>
  <div class="page">
    <p class="title">출석 기록</p>
    <p>{{ status }}</p>
    <p>{{ details }}</p>
    <button :disabled="status!=='대기 중'" @click="run">시작</button>
    <button v-if="mobile" :disabled="status!=='완료 121'" @click="resume">보류</button>
  </div>
</template>`);
    run('build','--bundler',bundler,'--platform',platform,'--project',app,'--out',out);
    if (platform==='android') {
      const text=execFileSync(join(sdk,'build-tools/36.0.0/aapt'),['dump','permissions',join(out,'Spinon.apk')],{encoding:'utf8'});
      assert.match(text,/android\.permission\.INTERNET/);
    }
    const load=name=>readFileSync(join(out,name));
    const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
    for (const {res} of pending.values()) res.destroy();
    pending.clear();
    upload=uploadServer();
    requests=[];
    aborted=0;
    try {
      const device=await host.start();
      async function snapshot(stage) {
        let rows,button,status;
        for (let i=0;i<16;i++) {
          await sleep(i===0 && stage==='result'?1700:250);
          rows=host.observe();
          button=rows.find(r=>r.label==='시작' && (r.tag==='button'||r.role?.endsWith('Button')));
          status=rows.find(r=>stage==='initial'?r.label==='대기 중':stage==='resume'?
            ['복귀 성공','조기 전달'].includes(r.label):/^(완료|실패) /.test(r.label))?.label;
          if (status && button) break;
        }
        console.log(platform,stage,status,requests.length);
        save(platform+'-'+stage,{rows,requests,forbidden,aborted,uploads:upload.events});
        host.capture(join(root,platform+'-'+stage+'.png'));
        assert.ok(status && button);
        return {button,status,rows};
      }
      const initial=await snapshot('initial');
      assert.equal(initial.button.enabled,true);
      const {x,y,width,height}=initial.button.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
      const result=await snapshot('result');
      assert.equal(result.status,web?'완료 98':'완료 121');
      assert.equal(result.button.enabled,false);
      const expected=web?'HEAD ReadableStream 204 ReadableStream':'HEAD null 204 null';
      assert.ok(result.rows.some(row=>row.label===expected));
      assert.equal(forbidden,0);
      assert.deepEqual(requests.map(r=>r.path),['/hello','/head','/post','/missing','/empty','/redirect','/broken','/wait',...(web?[]:['/oversize',...Array(8).fill('/batch')]),'/end','/form','/blob',...tails,...(web?[]:['/unknown-size'])]);
      const find=path=>requests.find(r=>r.path===path);
      for (const key of ['fixed','chunked','broken']) {
        assert.equal(find('/first/'+key).releasedBy,'/ack/'+key);
      }
      if (!web) {
        for (const key of ['abort','cancel']) assert.equal(find('/first/'+key).closed,true);
      }
      assert.ok(requests.every(r=>!r.expired));
      assert.ok(requests.every(r=>!r.auth && !r.cookie));
      assert.equal(requests[1].method,'HEAD');
      assert.equal(requests[2].method,'POST');
      assert.equal(requests[2].body,'00017fff');
      assert.deepEqual(find('/form').form,{values:['하나','둘'],name:'테스트.bin',type:'application/octet-stream',bytes:'00017fff'});
      assert.equal(find('/blob').body,'00017fff');
      assert.equal(aborted,1);
      if (web) {
        assert.ok(upload.events.every(r=>r.method==='OPTIONS'));
      } else {
        assert.deepEqual(upload.events.map(e=>e.name),['ok','abort','early','overflow','invalid']);
        for (const row of upload.events) {
          assert.equal(row.method,'POST');
          assert.equal(row.credential,false);
          assert.equal(row.encoding,'chunked');
          assert.equal(row.ack,row.name!=='early');
          assert.equal(row.bytes,row.name==='ok'?'414243444546':'4142');
          assert.equal(row.ended,row.name==='ok');
          assert.equal(row.name==='early'?row.connectionClosed:row.closed,true);
        }
      }
      if (!web) {
        const action=result.rows.find(r=>r.label==='보류' && r.enabled && r.role?.endsWith('Button'));
        const frame=action.frame;
        host.tap(...[frame.x+frame.width/2,frame.y+frame.height/2].map(n=>String(Math.round(n))));
        await sleep(350);
        assert.equal(requests.at(-1).path,'/resume');
        if (platform==='android') host.android('input','keyevent','3');
        else {
          const {PATH,USER,HOME,TMPDIR,IDB}=process.env;
          execFileSync(IDB||'idb',['--companion',socket,'ui','button','HOME'],
            {env:{PATH,USER,HOME,TMPDIR},timeout:15000,stdio:'pipe'});
        }
        await sleep(4200);
        if (platform==='android') host.android('am','start','-n',device.app+'/dev.spinon.counter.SpinonActivity');
        else execFileSync('xcrun',[...simctl,'launch',ios,device.app]);
        await sleep(900);
        assert.equal((await snapshot('resume')).status,'복귀 성공');
        assert.equal(forbidden,0);
      }
    } finally { host.close(); }
  }
} finally {
  for (const spec of forwards) reverse('--remove',spec);
  for (const s of [server,other]) { s.close(); s.closeAllConnections(); }
}

writeFileSync(join(app,'spinon.json'),JSON.stringify(config));
writeFileSync(join(app,'App.vue'),`<script setup>
const status=typeof fetch === 'undefined' ? '전송 없음' : '설정 오류'
</script>
<template>
  <div class="page"><p class="title">출석 기록</p><p>{{ status }}</p></div>
</template>`);
for (const [platform,id] of [['android',android],['ios',ios]]) {
  const out=join(root,platform+'-default');
  run('build','--bundler',bundler,'--platform',platform,'--project',app,'--out',out);
  let internet;
  if (platform==='android') {
    const text=execFileSync(join(sdk,'build-tools/36.0.0/aapt'),['dump','permissions',join(out,'Spinon.apk')],{encoding:'utf8'});
    internet=text.includes('android.permission.INTERNET');
    assert.equal(internet,false);
  }
  const host=mobile(platform,out,JSON.parse(readFileSync(join(out,'preview.json'))),id,socket);
  try {
    await host.start();
    let rows;
    for (let i=0;i<12;i++) {
      await sleep(250);
      rows=host.observe();
      if (rows.some(r=>r.label==='전송 없음')) break;
    }
    save(platform+'-default',{rows,internet});
    host.capture(join(root,platform+'-default.png'));
    assert.ok(rows.some(r=>r.label==='전송 없음'));
    console.log(platform,'기본 설정 확인');
  } finally { host.close(); }
}
