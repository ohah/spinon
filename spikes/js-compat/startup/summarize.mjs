import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

const targets={ios:2284950721,android:2874776771};
const modes=['raw','min','cache','snapshot'];
const fields=['revision','version','tag','flags','target','cpu','sha','kind'];
const stages=['isolate','context','compile','run','read','total'];
const revision=readFileSync(new URL('../../../tools/v8/v8-revision.txt',import.meta.url),'utf8').trim();
const positive=v=>assert.ok(Number.isSafeInteger(v)&&v>0);
const entries=(keys,fn)=>Object.fromEntries(keys.map((key,i)=>[key,fn(key,i)]));

function distribution(samples){
  const sorted=samples.toSorted((a,b)=>a-b);
  const n=sorted.length;
  const median=(sorted[Math.floor((n-1)/2)]+sorted[Math.floor(n/2)])/2;
  return {median,p95:sorted[Math.ceil(.95*n)-1]};
}

function buildInfo(build){
  assert.equal(build.rev,revision);
  assert.equal(build.node,'v24.20.0');
  assert.deepEqual(build.versions,{react:'19.2.8',vite:'8.3.1','@rspack/core':'2.2.7'});
  assert.equal(build.expected,'19.2.8/256/5660452');
  assert.equal(build.entry,'149ff56d13c1da46f67f887b10d43a8090736ce5e20bf4092b8cba31432537bc');
  assert.deepEqual(build.inputs.map(v=>[v.bytes,v.sha]),[
    [36285,'bdbf7c456d37548f3f508ed39c295cb7b146dcadaa1fa8bf0141c664b61c791e'],
    [23601,'cf915139e034901fda92d16c14803206012d362778f004c8c25f3b212cda3aa3'],
    [46920,'fa980e045b9fe6d2e203e4184b190c08e5a1e6b899b0e282baf625adcd94da47'],
    [23533,'30e522bee79924ed7eed6e26619c98071c018ccd0b454695fb6999b9b5b6ef6c'],
  ]);
  return entries(['vite','rspack'],bundler=>{
    const pair=build.inputs.filter(v=>v.bundler===bundler);
    assert.deepEqual(pair.map(v=>v.minify),[false,true]);
    assert.ok(pair[1].bytes<pair[0].bytes);
    assert.notEqual(pair[0].sha,pair[1].sha);
    for(const row of pair){
      positive(row.bytes);
      positive(row.buildUs);
      assert.match(row.sha,/^[a-f0-9]{64}$/);
    }
    return {raw:pair[0].sha,min:pair[1].sha};
  });
}

function verifyProcess(source,target,bundler,hashes,expected){
  const [header,prep,checks,...rows]=source.trimEnd().split('\n').map(line=>JSON.parse(line));
  const {initNs,...id}=header;
  assert.deepEqual(id,{target,cpu:'arm64',revision,version:'15.6.0 (candidate)',tag:targets[target],
    flags:'default',bundler,...hashes});
  positive(initNs);
  const metrics=['cacheBytes','prepareNs','serializeNs','snapshotBytes','createNs','freezeNs'];
  assert.deepEqual(Object.keys(prep).sort(),metrics.sort());
  metrics.forEach(k=>positive(prep[k]));
  assert.ok(prep.prepareNs>=prep.serializeNs && prep.createNs>=prep.freezeNs);
  assert.deepEqual(checks,{cache:0,changedCache:2,snapshot:true,changedSnapshot:false});
  assert.equal(rows.length,73);
  let index=0;
  function next(round,request,changed='',rejected=false){
    const {ns,...actual}=rows[index++];
    const mode=changed?'min':request;
    const cache=mode!=='cache'?'none':rejected?'rejected':'accepted';
    assert.deepEqual(actual,{round,seed:index,mode,request,changed,cache,value:expected+'/'+index});
    assert.equal(ns.length,6);
    ns.forEach((v,i)=>{
      if(mode==='snapshot'&&(i===2||i===3)) assert.equal(v,null);
      else positive(v);
    });
    assert.equal(ns.slice(0,5).reduce((sum,v)=>sum+(v??0),0),ns[5]);
    return ns;
  }
  for(const kind of ['cache','snapshot']) for(const field of fields) next(-3,kind,field);
  next(-3,'cache','',true);
  const measured=entries(modes,()=>[]);
  for(let round=-2;round<12;round++){
    for(let slot=0;slot<4;slot++){
      const mode=modes[(round+4+slot)%4];
      const ns=next(round,mode);
      if(round>=0) measured[mode].push(ns);
    }
  }
  assert.equal(index,rows.length);
  return {cost:{initNs,...prep},measured};
}

export function summarize(dir){
  const read=file=>readFileSync(join(dir,file),'utf8');
  const build=JSON.parse(read('build.json'));
  const inputs=buildInfo(build);
  const names=new Set();
  const samples=new Set();
  const groups=[];
  for(const [target,tag] of Object.entries(targets)){
    const gn=read(target+'.gn').trim().split('\n');
    for(const entry of ['target_os = "'+target+'"','target_cpu = "arm64"','is_debug = false',
      'v8_monolithic = true','v8_enable_i18n_support = false','v8_jitless = false',
      'v8_use_external_startup_data = false',...(target==='ios'?['target_environment = "simulator"']:[])]){
      assert.ok(gn.includes(entry),entry);
    }
    for(const [bundler,hashes] of Object.entries(inputs)){
      const runs=[1,2,3].map(n=>{
        const name=[target,bundler,n].join('-');
        names.add(name);
        const source=read(name+'.jsonl');
        assert.ok(!samples.has(source),'중복 프로세스');
        samples.add(source);
        return verifyProcess(source,target,bundler,hashes,build.expected);
      });
      const prepared=entries(Object.keys(runs[0].cost),k=>runs.map(p=>p.cost[k]));
      const timingsNs=entries(modes,mode=>{
        const totalsNs=runs.map(p=>distribution(p.measured[mode].map(v=>v[5])));
        const all=runs.flatMap(p=>p.measured[mode]);
        const stats=entries(stages,(_,i)=>all[0][i]===null?null:distribution(all.map(v=>v[i])));
        return {count:all.length,totalsNs,...stats};
      });
      groups.push({target,bundler,tag,prepared,timingsNs});
    }
  }
  const starts=read('starts.txt').trim().split('\n');
  assert.equal(starts.length,names.size);
  for(const line of starts){
    const [name,date]=line.split(' ');
    assert.ok(names.delete(name)&&Number.isFinite(Date.parse(date)));
  }
  assert.equal(readdirSync(dir).filter(file=>file.endsWith('.jsonl')).length,samples.size);
  return {processes:samples.size,measured:samples.size*48,warmups:samples.size*8,
    metadataFallbacks:samples.size*16,rejectedFallbacks:samples.size,groups};
}

if(process.argv[1]&&import.meta.url===pathToFileURL(resolve(process.argv[1])).href)
  console.log(JSON.stringify(summarize(process.argv[2]),null,2));
