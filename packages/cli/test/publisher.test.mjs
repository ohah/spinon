import test from 'node:test';
import {setTimeout as sleep} from 'node:timers/promises';
import assert from 'node:assert/strict';
import { execFile, spawnSync } from 'node:child_process';
import { createServer } from 'node:http';
import { createHash, generateKeyPairSync, sign } from 'node:crypto';
import { existsSync, mkdirSync, readlinkSync, symlinkSync, readdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { signLocalUpdate } from '../src/ota-release.mjs';

const cli = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
function invoke(status, ...args) {
  const result = spawnSync(process.execPath,[cli,...args,'--json'],{encoding:'utf8',timeout:200000});
  assert.equal(result.status,status,result.stderr || result.stdout);
  const packet = JSON.parse(result.stdout);
  assert.equal(packet.ok,status === 0);
  return packet.data ?? packet.error;
}

test('개발용 발행 명령은 서명된 기준과 목적 경로를 생략할 수 없다',()=>{
  for (const args of [['publish-local','--graph','candidate'],['pull-local','--base','base'],
    ['pull-local','--store','one','--store','two'],['publish-local','--out','out'],['gc-local','--store','a'],
    ['gc-local','--apply','--apply'],['gc-local','--apply=false'],['gc-local','--targets','t','--config','c']]) {
    assert.equal(invoke(2,...args).code,'USAGE');
  }
});

function download(status, ...args) {
  return new Promise((resolve,reject)=>{
    execFile(process.execPath,[cli,'pull-url',...args,'--json'],{timeout:200000},(error,stdout,stderr)=>{
      try {
        assert.equal(error?.code ?? 0,status,stderr || stdout);
        const packet=JSON.parse(stdout);
        assert.equal(packet.ok,status===0);
        resolve(packet.data ?? packet.error);
      } catch (failure) { reject(failure); }
    });
  });
}

test('네트워크를 열기 전에 주소와 수신 제한 및 중복 옵션을 검사한다',()=>{
  const base=['pull-url','--config','target','--base','base','--out','new','--url'];
  for (const url of ['file:///no','http://example.org/x','https://user:pass@example.org','ftp://example.org','https://example.org/#wrong']) {
    assert.equal(invoke(2,...base,url).code,'USAGE');
  }
  for (const ms of ['0','-1','1.5','300001','NaN']) {
    assert.equal(invoke(2,...base,'https://example.org/','--timeout-ms',ms).code,'USAGE');
  }
  assert.equal(invoke(2,'pack-local','--graph','new').code,'USAGE');
  assert.equal(invoke(2,...base,'https://example.org/','--url','https://example.org/').code,'USAGE');
});

test('저장 위치가 사용 중이면 서버에 요청하지 않고 기존 항목을 유지한다',async t=>{
  const root=mkdtempSync(join(tmpdir(),'spinon-수신-'));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  const calls=[];
  const server=createServer((req,res)=>{
    calls.push(req.url);
    res.writeHead(404);
    res.end();
  });
  await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
  t.after(()=>server.close());
  const url='http://127.0.0.1:'+server.address().port;
  mkdirSync(join(root,'폴더'));
  writeFileSync(join(root,'파일'),'보존');
  symlinkSync('없음',join(root,'링크'));
  symlinkSync('파일',join(root,'별칭'));
  const before=readdirSync(root).sort();
  const args=['--config','target','--base','base'];
  const request=(code,key,...extra)=>download(code,...args,'--url',url+'/'+key,
    '--out',join(root,key),...extra);
  assert.equal((await request(2,'파일','--max-wire-bytes=0')).code,'USAGE');
  for(const key of ['폴더','파일','링크','별칭','파일/자손']){
    const error=await request(3,key);
    assert.equal(error.code,'PROJECT');
    assert.equal(error.details.reason,'TransportOrStorage');
    assert.deepEqual(calls,[]);
  }
  assert.equal((await request(3,'free')).details.reason,'HttpStatus');
  assert.deepEqual(calls,['/free']);
  assert.equal(readFileSync(join(root,'파일'),'utf8'),'보존');
  assert.equal(readlinkSync(join(root,'링크')),'없음');
  assert.equal(readlinkSync(join(root,'별칭')),'파일');
  assert.deepEqual(readdirSync(join(root,'폴더')),[]);
  assert.deepEqual(readdirSync(root).sort(),before);
  t.diagnostic(JSON.stringify({requests:calls,skipped:5}));
});

test('전송량 상한은 지원하는 명령의 10진 정수로 제한한다',()=>{
  for(const [command,key] of [['pack-local','--graph'],['pull-url','--url'],['publish-local','--graph']]){
    const args=[command,'--config','target','--base','base',command==='publish-local'?'--store':'--out','out',key,'http://127.0.0.1:1/'];
    for(const n of ['0','01','-1','+1',' 1','1.5','1e1','276824065','999999999999']){
      assert.equal(invoke(2,...args,'--max-wire-bytes='+n).code,'USAGE');
    }
    assert.equal(invoke(2,...args,'--max-wire-bytes').code,'USAGE');
    assert.equal(invoke(2,...args,'--max-wire-bytes=1','--max-wire-bytes=2').code,'USAGE');
  }
  assert.equal(invoke(2,'pull-local','--store','x','--base','a','--config','c','--out','y','--max-wire-bytes=1').code,'USAGE');
  const graph=['graph','--platform','android','--app-id','dev.app','--runtime-id','1',
    '--out','unused','--max-wire-bytes=1'];
  for(const flags of [[],['--embed'],['--ota-preview','missing'],['--embed','--ota-preview','missing','--max-wire-bytes=2']]){
    assert.equal(invoke(2,...graph,...flags).code,'USAGE');
  }
});

test('추가 기록 한도는 서명 앱의 graph에서만 한 번 지정한다',()=>{
  const graph=['graph','--platform','android','--app-id','dev.app','--runtime-id','1','--out','unused'];
  const cap='--max-staging-bytes=0';
  for(const flags of [[],['--embed'],['--ota-preview','missing'],['--embed','--ota-preview','missing',cap]]){
    assert.equal(invoke(2,...graph,...flags,cap).code,'USAGE');
  }
  for(const cmd of ['pack-local','publish-local','pull-url','build']){
    assert.equal(invoke(2,cmd,cap).code,'USAGE');
  }
  assert.equal(invoke(2,...graph,'--embed','--ota-preview','missing','--max-staging-bytes').code,'USAGE');
});

test('저장 전 크기 확인은 출력 경로와 함께 쓰거나 다른 명령에 지정할 수 없다',()=>{
  const input=['pack-local','--graph','graph','--base','base','--config','target'];
  for(const flags of [[],['--dry-run','--out','unused'],['--dry-run','--dry-run'],
    ['--dry-run=false'],['--dry-run','--max-wire-bytes=0'],['--dry-run','extra']]){
    assert.equal(invoke(2,...input,...flags).code,'USAGE');
  }
  for(const cmd of ['publish-local','pull-url','gc-local','measure-local']){
    assert.equal(invoke(2,cmd,'--dry-run').code,'USAGE');
  }
});

// 전송 파일을 독립적으로 읽고 기준과 후보의 실제 객체 바이트를 대조한다.
function readSizes(raw,base,directory,manifest) {
  const known=new Set(JSON.parse(readFileSync(join(base,'manifest.json'))).objects.map(o=>o.id));
  let offset=0;
  const take=n=>{
    assert.ok(n<=raw.length-offset);
    offset+=n;
    return raw.subarray(offset-n,offset);
  };
  const field=()=>take(take(4).readUInt32BE());
  assert.equal(take(4).toString(),'SPU1');
  assert.deepEqual(field(),readFileSync(join(directory,'release.json')));
  assert.deepEqual(take(64),readFileSync(join(directory,'release.sig')));
  assert.deepEqual(field(),readFileSync(join(directory,'manifest.json')));
  let metadataBytes=offset, payloadBytes=0, reusedBytes=0, targetBytes=0, gzipSavingsBytes=0;
  for(const {id} of manifest.objects){
    const path=join('objects',id.slice(7));
    const original=readFileSync(join(directory,path));
    targetBytes+=original.length;
    if(known.has(id)){
      assert.deepEqual(original,readFileSync(join(base,path)));
      reusedBytes+=original.length;
      continue;
    }
    metadataBytes+=5;
    const mode=take(1)[0];
    assert.ok(mode===0||mode===1);
    const payload=field();
    payloadBytes+=payload.length;
    if(mode)gzipSavingsBytes+=original.length-payload.length;
    assert.deepEqual(mode?gunzipSync(payload,{maxOutputLength:64*1024*1024}):payload,original);
  }
  assert.equal(offset,raw.length);
  assert.equal(metadataBytes+payloadBytes,raw.length);
  return {metadataBytes,payloadBytes,reusedBytes,targetBytes,gzipSavingsBytes};
}

// 실제 unpack-stdin에 묶음 전체를 보낸 뒤 HTTP 응답의 끝만 보류한다.
// CLI의 종료와 별개로 실제 검증기 PID, 전용 실행 파일과 임시 폴더를 확인한다.
async function interruptTransfer(t,root,url,args,out,bytes){
  const temp=mkdtempSync(join(root,'취소-'));
  const marker=join(root,'sent');
  const hook=join(root,'watch.cjs');
  writeFileSync(hook,`
    const cp=require('node:child_process'),fs=require('node:fs');
    const spawn=cp.spawn;
    cp.spawn=function(binary,args,...rest){
      const child=spawn.call(this,binary,args,...rest);
      if(args[0]==='unpack-stdin'){
        let sent=0;
        const write=child.stdin.write;
        child.stdin.write=function(chunk,...options){
          const result=write.call(this,chunk,...options);
          sent+=chunk.length;
          if(sent===${bytes}){
            fs.writeFileSync(process.env.MARKER+'.new',JSON.stringify({pid:child.pid,sent}));
            fs.renameSync(process.env.MARKER+'.new',process.env.MARKER);
          }
          return result;
        };
      }
      return child;
    };
    require('node:module').syncBuiltinESMExports();
  `);
  let cliProcess;
  const env={...process.env,MARKER:marker,TMPDIR:temp,TMP:temp,TEMP:temp};
  const done=new Promise(resolve=>{
    cliProcess=execFile(process.execPath,['--require',hook,cli,'pull-url',...args,
      '--url',url+'/cancel','--out',out,'--json'],{env,timeout:200000},
      (error,stdout,stderr)=>resolve({signal:error?.signal,stdout,stderr}));
  });
  try{
    const deadline=Date.now()+190000;
    while(!existsSync(marker)&&cliProcess.exitCode===null&&cliProcess.signalCode===null&&Date.now()<deadline)
      await sleep(20);
    assert.ok(existsSync(marker),'검증기에 묶음을 보내지 못했습니다');
    const {pid,sent}=JSON.parse(readFileSync(marker));
    assert.ok(Number.isSafeInteger(pid)&&pid>0);
    assert.equal(sent,bytes);
    assert.equal(process.kill(pid,0),true);
    assert.ok(cliProcess.kill('SIGINT'));
    assert.deepEqual(await done,{signal:'SIGINT',stdout:'',stderr:''});
    assert.throws(()=>process.kill(pid,0),{code:'ESRCH'});
    assert.equal(existsSync(out),false);
    assert.deepEqual(readdirSync(temp),[]);
    assert.ok(!readdirSync(root).some(s=>s.startsWith('.spinon-download-')));
    t.diagnostic(JSON.stringify({cancel:'SIGINT',sent,validator:'closed',leftovers:0,published:false}));
  }finally{
    if(cliProcess.exitCode===null&&cliProcess.signalCode===null)cliProcess.kill('SIGTERM');
    await done;
  }
}

// 서명과 그래프 지문은 맞고 진입 조건 하나만 틀린 SPU1을 만든다.
function incompatibleBundle(raw,privateKey,change) {
  const releaseEnd=8+raw.readUInt32BE(4);
  const graphStart=releaseEnd+64+4;
  const headerEnd=graphStart+raw.readUInt32BE(graphStart-4);
  assert.ok(headerEnd<raw.length);
  const release=JSON.parse(raw.subarray(8,releaseEnd));
  const graph=JSON.parse(raw.subarray(graphStart,headerEnd));
  assert.equal(graph.snapshotId,release.snapshotId);
  if(change==='id')graph.snapshotId+='.other';
  else graph.features.find(feature=>feature.id==='main').id='another';
  const body=Buffer.from(JSON.stringify(graph));
  release.graphSha256=createHash('sha256').update(body).digest('hex');
  const message=Buffer.from(JSON.stringify(release));
  const signature=sign(null,Buffer.concat([Buffer.from('spinon-ota-release-v1\0'),message]),privateKey);
  const field=bytes=>{
    const size=Buffer.alloc(4);
    size.writeUInt32BE(bytes.length);
    return Buffer.concat([size,bytes]);
  };
  const header=Buffer.concat([raw.subarray(0,4),field(message),signature,field(body)]);
  return {header,payload:raw.subarray(headerEnd)};
}

// 서버가 유효한 객체를 보내기 전에 오류를 판정할 수 있는 네 가지 입력이다.
function rejectedHeaders(raw,bundles) {
  const signedEnd=8+raw.readUInt32BE(4)+64;
  const signature=Buffer.from(raw.subarray(0,signedEnd));
  signature[signedEnd-1]^=1;
  const hash=Buffer.from(raw.subarray(0,signedEnd+4+raw.readUInt32BE(signedEnd)));
  // JSON 문법은 유지하고 서명한 매니페스트의 원문만 바꾼다.
  const at=hash.indexOf('"snapshotId":',signedEnd+4);
  assert.ok(at>=signedEnd+4);
  hash[at+1]='S'.charCodeAt(0);
  return new Map([
    ['/id',{...bundles.id,reason:'Incompatible',fixed:true}],
    ['/feature',{...bundles.feature,reason:'Incompatible'}],
    ['/signature',{header:signature,reason:'Signature',fixed:true,payload:raw.subarray(signedEnd)}],
    ['/hash',{header:hash,reason:'Integrity'}],
  ]);
}

async function checkTransfer(t,root,base,config,directory,manifest,reused,negative,privateKey) {
  const archive = join(root,'delta.spu');
  const args=['--config',config,'--base',base];
  const pack=['pack-local',...args,'--graph',directory,'--out',archive];
  const measure=['pack-local',...args,'--graph',directory,'--dry-run'];
  const before=readdirSync(root,{recursive:true}).sort();
  const preview=invoke(0,...measure);
  assert.deepEqual(readdirSync(root,{recursive:true}).sort(),before);
  const report=invoke(0,...pack);
  const raw=readFileSync(archive);
  const sizes=readSizes(raw,base,directory,manifest);
  assert.ok(!Object.hasOwn(report,'sizes'));
  assert.equal(sizes.targetBytes,sizes.reusedBytes+report.fetchedBytes);
  assert.equal(sizes.payloadBytes+sizes.gzipSavingsBytes,report.fetchedBytes);
  assert.deepEqual(preview,{...report,sizes,dryRun:true,maxWireBytes:276824064,
    remainingBytes:276824064-report.wireBytes});
  assert.equal(report.snapshotId,manifest.snapshotId);
  assert.equal(report.wireBytes,raw.length);
  const bundles={id:incompatibleBundle(raw,privateKey,'id'),feature:incompatibleBundle(raw,privateKey,'feature')};
  // 실제 정적 라이브러리를 연결한 호스트 시험에서는 같은 헤더로 C 콜백도 확인한다.
  const host=process.env.SPINON_OTA_WIRE_TEST_BINARY;
  let hostCheck;
  if(host){
    // C 호스트 입력에는 실제 객체를 붙인다. 읽기 콜백이 헤더 끝을 넘으면 실패한다.
    const input=change=>{
      const {header,payload}=bundles[change];
      const path=join(root,change+'.spu');
      writeFileSync(path,Buffer.concat([header,payload]),{flag:'wx'});
      return [path,String(header.length)];
    };
    const c=JSON.parse(readFileSync(config));
    const args=[base,c.applicationId,c.platform,c.architecture,c.runtimeId,join(root,'수신'),
      c.channel,c.dataVersion,c.keyId,archive,
      ...input('id'),...input('feature')];
    const result=spawnSync(host,args,{input:Buffer.from(c.publicKey),encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,0,result.stderr);
    hostCheck=result.stdout.trim();
    assert.equal(hostCheck,'wire='+raw.length+' rejected=3 id='+args[11]+' feature='+args[13]+' installed=1');
  }
  assert.equal(report.fetchedObjects,manifest.objects.length-reused);
  assert.equal(report.reusedObjects,reused);
  assert.equal(invoke(3,...pack).code,'PROJECT');
  assert.deepEqual(readFileSync(archive),raw);
  const capped=join(root,'capped.spu');
  const exact=['--max-wire-bytes',String(raw.length)];
  const over=['--max-wire-bytes',String(raw.length-1)];
  const budget=[...pack.slice(0,-1),capped];
  assert.deepEqual(invoke(0,...measure,...exact),
    {...report,sizes,dryRun:true,maxWireBytes:raw.length,remainingBytes:0});
  for(const limit of [raw.length-1,1]){
    const error=invoke(3,...measure,'--max-wire-bytes',String(limit));
    assert.equal(error.code,'PROJECT');
    assert.deepEqual(error.details,{reason:'Size',wireBytes:raw.length,maxWireBytes:limit,
      excessBytes:raw.length-limit,sizes});
  }
  if(negative){
    const sig=join(directory,'release.sig');
    const original=readFileSync(sig);
    const broken=Buffer.from(original);
    broken[0]^=1;
    try {
      writeFileSync(sig,broken);
      for(const flags of [measure,budget]){
        assert.equal(invoke(3,...flags).details.reason,'Signature');
      }
    } finally {writeFileSync(sig,original);}
    const wrongBase=['pack-local','--config',config,'--base',directory,'--graph',directory];
    const error=invoke(3,...wrongBase,'--dry-run');
    assert.deepEqual(error,invoke(3,...wrongBase,'--out',capped));
    assert.equal(existsSync(capped),false);
  }
  assert.deepEqual(readFileSync(archive),raw);
  assert.equal(invoke(3,...budget,'--max-wire-bytes','1').details.reason,'Size');
  assert.equal(existsSync(capped),false);
  assert.equal(invoke(3,...budget,...over).details.reason,'Size');
  assert.equal(existsSync(capped),false);
  assert.deepEqual(invoke(0,...budget,...exact),report);
  assert.equal(invoke(3,...budget,'--max-wire-bytes','1').code,'PROJECT');
  assert.deepEqual(readFileSync(capped),raw);
  const calls=[];
  const refused=rejectedHeaders(raw,bundles);
  let conflictEntries;
  const server=createServer((req,res)=>{
    calls.push(req.url);
    assert.equal(req.headers['accept-encoding'],'identity');
    const rejection=refused.get(req.url);
    if(rejection){
      const {fixed,header,payload}=rejection;
      if(fixed)res.writeHead(200,{'content-length':header.length+payload.length});
      rejection.closed=new Promise(resolve=>res.once('close',()=>resolve(!res.writableEnded)));
      res.write(header);
      return;
    }
    switch(req.url) {
      case '/cancel': res.write(raw); return;
      case '/stall': res.write(raw.subarray(0,12)); return;
      case '/headers': return;
      case '/declared?private=unused':
        res.writeHead(200,{'content-length':raw.length});
        return res.flushHeaders();
      case '/huge':
        res.writeHead(200,{'content-length':'9007199254740993'});
        return res.flushHeaders();
      case '/prefix?private=unused':
        res.write(raw.subarray(0,8));
        return;
      case '/move': res.writeHead(302,{location:'/file'}); break;
      case '/range': res.writeHead(206); break;
      case '/compression': res.writeHead(200,{'content-encoding':'gzip'}); break;
      case '/size': res.writeHead(200,{'content-length':String(264*1024*1024+1)}); break;
      case '/bad': {
        const wrong=Buffer.from(raw);
        wrong[12]^=1;
        return res.end(wrong);
      }
      case '/cut': return res.end(raw.subarray(0,raw.length-1));
      case '/tail': return res.end(Buffer.concat([raw,Buffer.of(1)]));
      case '/broken':
        res.writeHead(200,{'content-length':String(raw.length+1),connection:'close'});
        return res.end(raw);
      case '/race':
        mkdirSync(out);
        writeFileSync(join(out,'다른 작업'),'유지');
        // 파일시스템이 돌려준 실제 이름을 그대로 대조한다.
        conflictEntries=readdirSync(out);
        return res.end(raw);
      case '/fixed': res.writeHead(200,{'content-length':raw.length}); return res.end(raw);
      case '/chunked':
      case '/file':
        for(let i=0;i<raw.length;i+=317) res.write(raw.subarray(i,i+317));
        break;
      default: res.writeHead(404);
    }
    res.end();
  });
  await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
  const url='http://127.0.0.1:'+server.address().port;
  const out=join(root,'received');
  try {
    const pull=(status,path,...extra)=>download(status,...args,'--url',url+path,'--out',out,...extra);
    if (negative) {
      assert.equal((await pull(2,'/fixed','--max-wire-bytes','0')).code,'USAGE');
      assert.deepEqual(calls,[]);
      const limited=['--max-wire-bytes','7','--timeout-ms','5000'];
      const stopped=[];
      for(const [route,expected] of [
        ['/declared?private=unused',{source:'content-length',declaredBytes:raw.length}],
        ['/huge',{source:'content-length'}],
        ['/prefix?private=unused',{source:'body',observedBytes:8}],
      ]){
        const error=await pull(3,route,...limited);
        assert.equal(error.code,'PROJECT');
        assert.deepEqual(error.details,{reason:'Size',maxWireBytes:7,...expected});
        assert.doesNotMatch(JSON.stringify(error),/unused|private=|127\.0\.0\.1/);
        assert.equal(existsSync(out),false);
        assert.ok(!readdirSync(root).some(s=>s.startsWith('.spinon-download-')));
        stopped.push(error.details);
      }
      assert.deepEqual(calls,['/declared?private=unused','/huge','/prefix?private=unused']);
      t.diagnostic(JSON.stringify({stopped}));
      for (const path of ['/move','/range','/compression','/bad','/size','/cut','/tail','/broken','/absent','/stall','/headers']) {
        const slow=path==='/headers' || path==='/stall';
        const error=await pull(3,path,...(slow ? ['--timeout-ms','350']:[]));
        assert.equal(error.code,'PROJECT');
        if (slow) assert.equal(error.details.reason,'Timeout');
        if (path==='/bad') assert.equal(error.details.reason,'Signature');
        if (path==='/size') assert.equal(error.details.reason,'Size');
        assert.equal(existsSync(out),false);
        assert.ok(!readdirSync(root).some(s=>s.startsWith('.spinon-download-')));
      }
      assert.ok(!calls.includes('/file'));
    }
    const rejected=[];
    for(const [route,row] of refused){
      const error=await pull(3,route,'--timeout-ms','5000');
      const closed=await Promise.race([row.closed,sleep(2000,false,{ref:false})]);
      rejected.push({route,bytes:row.header.length,closed,reason:error.details.reason});
      assert.equal(closed,true);
      assert.equal(error.code,'PROJECT');
      assert.deepEqual(error.details,{reason:row.reason});
      assert.match(error.message,{Incompatible:/진입점/,Signature:/공개 키/,Integrity:/매니페스트/}[row.reason]);
      assert.ok(!JSON.stringify(error).includes(root) && !JSON.stringify(error).includes(url));
      assert.equal(calls.filter(path=>path===route).length,1);
      assert.equal(existsSync(out),false);
      assert.ok(!readdirSync(root).some(s=>s.startsWith('.spinon-download-')));
    }
    for(const endpoint of ['/fixed','/chunked']){
      const result=await pull(3,endpoint,...over);
      assert.equal(result.code,'PROJECT');
      assert.deepEqual(result.details,{reason:'Size',maxWireBytes:raw.length-1,...(
        endpoint==='/fixed'?{source:'content-length',declaredBytes:raw.length}:
          {source:'body',observedBytes:raw.length}
      )});
      assert.equal(existsSync(out),false);
      assert.ok(!readdirSync(root).some(s=>s.startsWith('.spinon-download-')));
      const path=join(root,endpoint.slice(1));
      assert.deepEqual(await download(0,...args,'--url',url+endpoint,'--out',path,...exact),report);
      for(const name of ['manifest.json','release.json','release.sig',
        ...manifest.objects.map(obj=>join('objects',obj.id.slice(7)))]){
        assert.deepEqual(readFileSync(join(path,name)),readFileSync(join(directory,name)));
      }
    }
    if(negative){
      const conflict=await pull(3,'/race');
      assert.equal(conflict.details.reason,'TransportOrStorage');
      assert.equal(conflictEntries.length,1);
      assert.deepEqual(readdirSync(out),conflictEntries);
      assert.equal(readFileSync(join(out,'다른 작업'),'utf8'),'유지');
      assert.ok(!readdirSync(root).some(s=>s.startsWith('.spinon-download-')));
      rmSync(out,{recursive:true});
    }
    await interruptTransfer(t,root,url,args,out,raw.length);
    assert.equal(calls.filter(path=>path==='/cancel').length,1);
    assert.deepEqual(await pull(0,'/file'),report);
    const sent=calls.length;
    assert.equal((await pull(3,'/file')).code,'PROJECT');
    assert.equal(calls.length,sent);
    assert.equal(calls.filter(path=>path==='/file').length,1);
    for (const path of ['manifest.json','release.json','release.sig',
      ...manifest.objects.map(obj=>join('objects',obj.id.slice(7)))]) {
      assert.deepEqual(readFileSync(join(out,path)),readFileSync(join(directory,path)));
    }
    assert.ok(!readdirSync(root).some(s=>s.startsWith('.spinon-download-')));
    return {...report,preview,rejected,...(hostCheck?{hostCheck}:{})};
  } finally {
    server.closeAllConnections();
    await new Promise(resolve=>server.close(resolve));
  }
}

for (const bundler of ['vite','rspack']) {
  for (const platform of ['android','ios']) {
    test(bundler+' '+platform+' 그래프의 발행, 재발행 거절과 수신 원본 검증',async t=>{
      const root = mkdtempSync(join(tmpdir(),'spinon-publish-'));
      t.after(()=>rmSync(root,{recursive:true,force:true}));
      const app = join(root,'앱');
      const config = join(root,'검증 설정.json');
      const store = join(root,'registry');
      const base = join(root,'base'), directory = join(root,'next'), out = join(root,'pulled');
      const applicationId = 'net.example.demo', runtimeId = 'dev.1';
      const {privateKey,publicKey} = generateKeyPairSync('ed25519');
      const scope = {channel:'stable',keyId:'dev',dataVersion:'db-1'};
      invoke(0,'create',app);
      writeFileSync(join(app,'stable.js'),"export const label = 'unchanged-menu';");
      writeFileSync(join(app,'App.jsx'),"export default () => <button onClick={()=>Promise.all([import('./detail.js'),import('./stable.js')])}>메뉴</button>;");
      const build = (dir,n)=>{
        writeFileSync(join(app,'detail.js'),'export const item = '+n+';');
        return invoke(0,'graph','--project',app,'--platform',platform,'--app-id',applicationId,
          '--runtime-id',runtimeId,'--bundler',bundler,'--out',dir);
      };
      const first = build(base,1), next = build(directory,2);
      assert.ok(next.chunks >= 2);
      writeFileSync(config,JSON.stringify({...scope,applicationId,runtimeId,...next.target,
        feature:'main',publicKey:[...Buffer.from(publicKey.export({format:'jwk'}).x,'base64url')]}));
      await signLocalUpdate({base,directory,privateKey,...scope,sequence:1,
        rollbackExpiresAt:Math.floor(Date.now()/1000)+3600});
      const args = ['--config',config,'--store',store,'--base',base];
      const publish = ['publish-local',...args,'--graph',directory];
      // 실제 SPU1 묶음 경계에서 실패와 재시도를 비교한다. 기존 발행에도 같은 후보를 쓴다.
      const file=join(root,'before-publish.spu');
      const pack=invoke(0,'pack-local','--config',config,'--base',base,'--graph',directory,'--out',file);
      const wireBytes=readFileSync(file).length;
      assert.equal(pack.wireBytes,wireBytes);
      const bounded=[...publish,'--max-wire-bytes',String(wireBytes)];
      const refused=invoke(3,...publish,'--max-wire-bytes='+String(wireBytes-1));
      assert.equal(refused.code,'PROJECT');
      assert.equal(refused.details.reason,'Size');
      assert.equal(existsSync(store),false);
      const saved=invoke(0,...bounded);
      const separate=join(root,'기존 발행');
      assert.deepEqual(invoke(0,'publish-local','--config',config,'--base',base,'--store',separate,'--graph',directory),saved);
      assert.equal(invoke(8,...bounded).details.reason,'Stale');
      assert.equal(saved.baseSnapshotId,first.snapshotId);
      assert.equal(saved.snapshotId,next.snapshotId);
      assert.equal(saved.writtenObjects + saved.reusedObjects,next.objects);
      assert.equal(saved.affectedScope,'app');
      assert.equal(invoke(8,...publish).details.reason,'Stale');
      const index = join(store,'publisher-v1','channels.json');
      const originalIndex = readFileSync(index);
      const garbage = Buffer.from('interrupted-upload');
      const orphan = join(store,'publisher-v1','objects',createHash('sha256').update(garbage).digest('hex'));
      writeFileSync(orphan,garbage,{flag:'wx'});
      const targets = join(root,'targets.json');
      const gc = ['gc-local','--store',store,'--targets',targets];
      for (const names of [[],[config,config],[config,'missing.json']]) {
        writeFileSync(targets,JSON.stringify(names));
        assert.equal(invoke(3,...gc,'--apply').code,'PROJECT');
        assert.deepEqual(readFileSync(orphan),garbage);
      }
      writeFileSync(targets,JSON.stringify([config.slice(root.length+1)]));
      // 일반 JSON 디코더에서 같은 이름으로 합쳐지는 두 채널을 실제 도구에 넘긴다.
      const decoded = JSON.parse(originalIndex);
      const [key, channel] = Object.entries(decoded.channels)[0];
      const escaped = '\\u'+key.charCodeAt(0).toString(16).padStart(4,'0')+key.slice(1);
      const repeated = originalIndex.toString().replace('"channels":{',()=>
        '"channels":{"'+escaped+'":'+JSON.stringify({...channel,releases:[]})+',');
      assert.notEqual(repeated,originalIndex.toString());
      assert.deepEqual(JSON.parse(repeated),decoded);
      writeFileSync(index,repeated);
      const refusedCommands = [publish,bounded,['pull-local',...args,'--out',out],gc,[...gc,'--apply']];
      for (const command of refusedCommands) {
        const refusal = invoke(3,...command);
        assert.equal(refusal.code,'PROJECT');
        assert.equal(refusal.details.reason,'State');
        assert.equal(readFileSync(index,'utf8'),repeated);
        assert.deepEqual(readFileSync(orphan),garbage);
        assert.equal(existsSync(out),false);
      }
      writeFileSync(index,originalIndex);
      t.diagnostic(JSON.stringify({bundler,platform,duplicateChannel:'State',commands:refusedCommands.length}));
      const preview = invoke(0,...gc);
      assert.deepEqual(preview,{applied:false,targets:1,graphs:0,objects:1,logicalBytes:garbage.length});
      assert.deepEqual(readFileSync(orphan),garbage);
      const collected = invoke(0,...gc,'--apply');
      assert.deepEqual(collected,{...preview,applied:true});
      assert.equal(existsSync(orphan),false);
      assert.deepEqual(invoke(0,...gc),{...preview,objects:0,logicalBytes:0});
      assert.deepEqual(readFileSync(index),originalIndex);
      const pulled = invoke(0,'pull-local',...args,'--out',out);
      const old = JSON.parse(readFileSync(join(base,'manifest.json')));
      const known = new Set(old.objects.map(obj => obj.id));
      const manifest = JSON.parse(readFileSync(join(directory,'manifest.json')));
      const reused = manifest.objects.filter(obj => known.has(obj.id)).length;
      assert.deepEqual(pulled,{updated:true,snapshotId:next.snapshotId,
        reusedObjects:reused,fetchedObjects:manifest.objects.length - reused});
      assert.equal(saved.reusedObjects,reused);
      assert.ok(reused>0 && reused<manifest.objects.length);
      assert.ok(manifest.objects.some(obj=>known.has(obj.id) &&
        readFileSync(join(directory,'objects',obj.id.slice(7))).includes('unchanged-menu')));
      for (const path of ['manifest.json','release.json','release.sig',
        ...manifest.objects.map(obj => join('objects',obj.id.slice(7)))]) {
        assert.deepEqual(readFileSync(join(out,path)),readFileSync(join(directory,path)));
      }
      assert.equal(existsSync(join(out,'maps')),false);
      assert.equal(invoke(3,'pull-local',...args,'--out',out).code,'PROJECT');
      const empty = join(root,'already-current');
      assert.deepEqual(invoke(0,'pull-local','--config',config,'--store',store,'--base',out,'--out',empty),
        {updated:false,snapshotId:null});
      assert.equal(existsSync(empty),false);
      const transfer=await checkTransfer(t,root,base,config,directory,manifest,reused,bundler==='vite' && platform==='android',privateKey);
      assert.equal(transfer.preview.wireBytes,wireBytes);
      assert.deepEqual(readFileSync(file),readFileSync(join(root,'delta.spu')));
      const publication={wireBytes,rejected:wireBytes-1,reason:refused.details.reason,sequence:saved.sequence};
      t.diagnostic(JSON.stringify({platform,bundler,chunks:next.chunks,...saved,collected,transfer,publication}));
    });
  }
}
