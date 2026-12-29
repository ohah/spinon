// 기존 SC-CSS-001의 미지정 판정과 같은 관측치를 쓰되 설정을 바꾼 대조군은 따로 검증한다.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {compare,groups,mobile,observations} from './comparison.mjs';

const base = process.argv[2];
const results = [];
assert.ok(base);
const raw = readFileSync(new URL(
  '../../../spec/internal/evidence/s08-font-default-2026-12-29/observation.json',import.meta.url));
assert.equal(createHash('sha256').update(raw).digest('hex'),
  '808621e5d57337921c7d263e14a45eb12945be8afa6891f6b60898355ca97e20');
const {profiles} = JSON.parse(raw);
const cases = [
  ['default',null],
  ['matched','Apple SD Gothic Neo'],
  ['alternate','Georgia'],
  ['reset','reset']
];

function verify(platform,file,dpr,group,font,lines) {
  const steps = lines.map(line=>line.split(' ')[0]);
  const index = step=>steps.indexOf(step);
  const check = (step,delta,want)=>assert.equal(lines[index(step)+delta],want);
  const config = ['font','invalid','repeat'];
  const reset = group==='reset';
  assert.deepEqual(steps.filter(step=>config.includes(step)),
    font ? [...reset?['font']:[],'font','invalid','repeat'] : []);
  if (font) {
    if (reset) check('scale',-1,'font 0 Helvetica');
    check('eval',1,'font 0 '+font);
    check('eval',2,'invalid 0 6');
    assert.equal(index('environment'),index('eval')+3);
    assert.match(lines[index('environment')],/ cacheHit=false cascadeRecomputedStyleElements=9 cascadeReusedStyleElements=0 /);
    assert.equal(index('repeat'),index('environment')+1);
    assert.match(lines[index('repeat')],/^repeat 0 environment_revision=1 layout=ready boxes=7 generation=1 document_revision=36 render_tree_revision=9 style_revision=0 /);
  }
  const record = mobile(platform,file,dpr,lines.filter((_,i)=>!config.includes(steps[i])));
  const expected = group==='alternate' ? profiles[3].runs[dpr-1].result : observations[dpr-1];
  const initial = group==='default' || reset;
  const {max,changes} = compare(record,dpr,false,expected);
  assert.equal(changes.length,initial ? 7 : 0);
  for (const {id,properties} of record.nodes) {
    if (groups.includes(id)) {
      assert.equal(properties['font-family'],initial?'serif':group==='matched'?'"'+font+'"':font);
    }
  }
  return {max,matched:45-changes.length};
}

for (const [group,font] of cases) {
  for (const platform of ['android','ios']) {
    for (const dpr of [1,2]) {
      const file = join(base,group,platform,String(dpr));
      const raw = readFileSync(file+'.txt','utf8').trimEnd();
      const check = text=>verify(platform,file,dpr,group,font,text.split('\n'));
      const result = check(raw);
      const corrupt = [
        ['pending -12','pending 0'],['stale -12','stale 0'],['"height":86','"height":87'],
        ['Arial, sans-serif','Arial'],['"font-family":"','"font-family":"extra'],
        ['"environment":1','"environment":0']
      ];
      if (font) corrupt.push(
        ['font 0 '+font,'font 0 other'], ['invalid 0 6','invalid 0 5'],
        ['repeat 0 environment_revision=1','repeat 0 environment_revision=2'],
        ['cascadeRecomputedStyleElements=9 cascadeReusedStyleElements=0',
          'cascadeRecomputedStyleElements=8 cascadeReusedStyleElements=1']
      );
      for (const [before,after] of corrupt) {
        const changed = raw.replaceAll(before,after);
        assert.notEqual(changed,raw,before);
        assert.throws(()=>check(changed),{name:'AssertionError'});
      }
      results.push(JSON.stringify({group,platform,dpr,...result,geometry:36,pixels:6,rejected:corrupt.length}));
    }
  }
}
const output = results.join('\n')+'\n';
if (process.argv.includes('--verify')) {
  assert.equal(output,readFileSync(join(base,'results.jsonl'),'utf8'));
  const records = {};
  for (const [group] of cases) {
    for (const [platform,extensions] of [['android',['txt','png']],['ios',['txt']]]) {
      for (const n of [1,2]) for (const ext of extensions) {
        const name = group+'/'+platform+'/'+n+'.'+ext;
        records[name] = createHash('sha256').update(readFileSync(join(base,name))).digest('hex');
      }
    }
  }
  assert.deepEqual(records,JSON.parse(readFileSync(join(base,'artifacts.json'),'utf8')).records);
}
process.stdout.write(output);
