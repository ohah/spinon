import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const stages = ['create', ...Array(12).fill('full'), 'reduce', ...Array(12).fill('single'), 'release', 'empty'];
const checkpoints = [1, ...Array.from({length:16}, (_,i)=>(i+1)*64)];

function number(s) {
  assert.match(s,/^(0|[1-9]\d*)$/);
  const v = Number(s);
  assert.ok(Number.isSafeInteger(v));
  return v;
}

function session() {
  let owner, caller, lastStart = 0;
  return (line, name, seq, revision, render, nodes, units, scanned, live, wrapper, result) => {
    const [kind, stage, ...fields] = line.split(' ');
    assert.equal(kind+' '+stage, name);
    for (const f of fields) assert.match(f,/^\w+=[^= ]+$/);
    const r = Object.fromEntries(fields.map(x=>x.split('=')));
    assert.equal(Object.keys(r).length, fields.length);
    owner ??= number(r.owner_tid);
    caller ??= number(r.caller_tid);
    assert.ok(owner>0 && caller>0 && owner!==caller);
    const start = number(r.document_collection_last_scan_start_ns);
    assert.ok(start>lastStart);
    lastStart = start;
    const expected = {
      owner_tid:owner, caller_tid:caller, seq, trace_cookie:seq, op:'eval', status:0,
      error:'none', cancel_requested:false, host_document_changed:name==='stage create',
      document_revision:revision, render_tree_revision:render,
      document_nodes:nodes, document_string_units:units, document_collection_scans:seq,
      document_collection_deferred:0, document_collection_poisoned:0, document_collection_error:'none',
      document_collection_live_handles:live, document_collection_scanned_handles:scanned,
      document_collection_empty_handles:scanned-live, document_collection_wrapper_root_buffer_bytes:wrapper,
      document_collection_reclaimed_node_buffer_bytes:result,
    };
    for (const [key,value] of Object.entries(expected)) assert.equal(r[key],String(value),name+' '+key);
    return number(r.document_collection_last_scan_us);
  };
}

export function costs(raw, platform) {
  const lines = raw.trimEnd().split(/\r?\n/);
  assert.equal(lines.length, stages.length*2);
  const check = session();
  return stages.map((stage,i)=>{
    const [prefix, elapsed, used, queued, ...extra] = lines[2*i].split(' ');
    assert.equal(extra.length,0);
    assert.equal(prefix,'scan_ns');
    const wall = number(elapsed), cpu = number(used);
    assert.ok(wall>0);
    if (platform==='ios') assert.equal(queued,'-1');
    const delay = queued==='-1' ? null : number(queued);
    const live = i<13 ? 16385 : i<26 ? 1 : 0;
    const inner = check(lines[2*i+1], 'stage '+stage, i+1, 130, 130, i<26?16385:0,
      i<26?16415:0, stage==='empty'?0:16385, live, 131072, 65540);
    // 단조 시계의 해상도가 μs인 환경의 양자화 차이를 허용한다.
    assert.ok(inner*1000 <= wall+1000);
    return {stage, wall, cpu, delay};
  });
}

export function repeats(raw) {
  const lines = raw.trimEnd().split(/\r?\n/);
  assert.equal(lines.pop(),'verified iterations=1024 hits=1024');
  assert.equal(lines.length,checkpoints.length);
  const check = session();
  checkpoints.forEach((n,i)=>check(lines[i],'repeat '+n, 3*n+1, 7*n, 2*n, 0, 0, 0, 0, 16, 12));
}

function distribution(rows) {
  const values = key=>{
    const a = rows.map(x=>x[key]).filter(x=>x!==null).sort((a,b)=>a-b);
    const p = n=>a[Math.ceil(n*a.length/100)-1] ?? null;
    return {n:a.length, p50:p(50), p95:p(95), max:p(100)};
  };
  return {wall:values('wall'), cpu:values('cpu'), delay:values('delay')};
}

export function verify(read) {
  const order = ['base-1','candidate-1','candidate-2','base-2','base-3','candidate-3'];
  const starts = read('starts.txt').trimEnd().split(/\r?\n/);
  assert.equal(starts.length,order.length);
  let last = 0;
  for (const [i,line] of starts.entries()) {
    const [run, at] = line.split(' ');
    assert.equal(run,order[i]);
    assert.equal(line,run+' '+at);
    assert.ok(Date.parse(at)>=last);
    last = Date.parse(at);
  }
  const builds = ['base','candidate'].map(name=>{
    const lines = read(name+'.sha256').trimEnd().split(/\r?\n/);
    assert.equal(lines.length,4);
    return ['ios-session','android-session','ios.gn','android.gn'].map((file,i)=>{
      const [hash, key] = lines[i].split('  ');
      assert.equal(key,file);
      assert.match(hash,/^[a-f0-9]{64}$/);
      return hash;
    });
  });
  const summary = {unit:'ns', repeatsPerPlatform:1024, checkpoints:checkpoints.length};
  for (const [index,platform] of ['ios','android'].entries()) {
    assert.notEqual(builds[0][index],builds[1][index]);
    assert.equal(builds[0][2+index],builds[1][2+index]);
    repeats(read(platform+'-repeat.log'));
    const result = summary[platform] = {};
    const seen = new Set();
    for (const mode of ['base','candidate']) {
      const runs = [1,2,3].map(i=>{
        const input = read(platform+'-'+mode+'-'+i+'.log');
        assert.ok(!seen.has(input));
        seen.add(input);
        return costs(input,platform);
      });
      const target = result[mode] = {};
      for (const stage of new Set(stages)) {
        const groups = runs.map(run=>run.filter(r=>r.stage===stage));
        target[stage] = {...distribution(groups.flat()), runs:groups.map(distribution)};
      }
    }
    for (const stage of ['full','single']) {
      assert.ok(result.candidate[stage].cpu.p50<result.base[stage].cpu.p50,platform+' '+stage);
    }
  }
  return summary;
}

if (import.meta.main) {
  console.log(JSON.stringify(verify(file=>readFileSync(join(process.argv[2],file),'utf8')), null, 2));
}
