import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { previousCollector } from './burst/recorded-host.mjs';

export const combinations=['web','android','ios'].flatMap(p=>['vite','rspack'].map(b=>[p,b]));
const expected=[
  ['initial','기록 없음','',false,false],
  ['typed','입력 73','73',true,false],
  ['saved','저장 1회','73',false,true],
  ['repeated','저장 1회','73',false,true],
  ['reset','기록 없음','',false,false],
];
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');
const project=new URL('../examples/record/',import.meta.url);
const inputs=['App.jsx','App.css','spinon.json','../../../../assets/spinon-icon-192.png',
  '../../scripts/check-record.mjs','../../scripts/record-host.mjs'];
const roles={
  android:{input:'android.widget.EditText',button:'android.widget.Button',img:'android.widget.ImageView',
    p:'android.widget.TextView',a:'android.widget.TextView',ul:'android.widget.ListView'},
  ios:{input:'AXTextField',button:'AXButton',img:'AXImage',p:'AXStaticText',a:'AXLink',ul:'AXGroup'},
};

export function verifyObservation(platform,tree,[stage,status,code,enabled,saved]) {
  const web=platform==='web';
  function find(tag,label) {
    const rows=tree.filter(n=>n.label===label && (web ? n.tag===tag : n.role===roles[platform][tag]));
    assert.equal(rows.length,1,platform+' '+stage+' '+tag+' '+label);
    return rows[0];
  }
  find('p','출석 기록');
  find('p',status);
  const field=find('input','번호');
  assert.ok(field.value===code || (!code && [null,'번호'].includes(field.value)));
  assert.equal(find('button','저장').enabled,enabled);
  const image=find('img','스피논');
  const link=find('a','다시 쓰기');
  if (web) {
    const order=['div/main','div/div','img/div','p/div','input/div','button/div','span/button','p/div','ul/div'];
    if (saved) order.push('li/ul','p/li');
    assert.deepEqual(tree.map(n=>n.tag+'/'+n.parent),[...order,'a/div']);
    assert.equal(image.image,192);
    find('span','저장');
    if (saved) assert.equal(find('p','참가자 73').parent,'li');
  } else {
    const lists=tree.filter(n=>n.role===roles[platform].ul);
    assert.equal(lists.length,Number(saved));
    if (platform==='android') {
      assert.equal(link.value,link.label);
      if (saved) find('p','참가자 73');
    } else if (saved) {
      const [{roleDescription,rowAtCenter:row}]=lists;
      assert.equal(roleDescription,'list');
      assert.equal(row.role,'AXStaticText');
      assert.equal(row.label,'참가자 73');
    }
  }
  if (!saved) assert.ok(!tree.some(n=>n.label==='참가자 73'));
}

export function recordInputs(framework,bundler) {
  if (framework !== undefined) assert.ok(['svelte','vue'].includes(framework));
  const files = framework ? ['App.'+framework, 'App.css', ...inputs.slice(3),
    '../../src/frameworks.mjs','../../../renderer/src/document.mjs',
    '../../../'+framework+'/src/document.mjs',
    ...(framework==='svelte'?['../../../svelte/src/renderer.mjs']:[])] : inputs;
  if (framework && bundler==='rspack') files.push('../../src/rspack.mjs','../../src/rspack-component.cjs');
  return Object.fromEntries(files.map(name=>[name,digest(readFileSync(new URL(name,project)))]));
}

// a35b1a6c8의 소스와 직접 대조한 지문이다. 종합 기록 전체가 일치할 때만 적용한다.
// 새 실행과 변경된 기록에는 현재 어댑터와 렌더러를 사용한다.
const previousHost='c66ce2879f5ef50d1a9a0f8fe70f3dec190e90d18f031a3b9e9703af402ef777';
function recordedRenderer(hashes,framework) {
  hashes['../../../renderer/src/document.mjs']='8f0a517fa504d456c2e37525cc86028c1b252f5e2f7eeb5a850cd1bd10cdf84b';
  if (framework==='vue') {
    hashes['../../../vue/src/document.mjs']='3fb7461551bb4eb68ffc7cb06c0b710f4dc092037f09f0cd22926f109c7d6051';
  } else {
    hashes['../../../svelte/src/document.mjs']='ffdaa269c5784724d54c353f3345dc8cd1fe76d0c1e784c68bf7b103b71042f6';
    hashes['../../../svelte/src/renderer.mjs']='bfb2274fa0b6d9230585c9cb61fcdbb19d114af2f6f1a1d6f736a1ea77a27aaf';
  }
}

function recordedInputs(framework,matrix,compiler) {
  const hashes = recordInputs(framework,compiler);
  if (!matrix) return hashes;
  const inputs = framework
    ? ['75f2ecbce8c0da9b0da92be1e05d235e7cfdaecec4054bb6e37e18bd280853a4','d72b0c664']
    : ['7c0dfaaf0c4eafe2a042bb4b4109d791c88cf22acc8d200f3573054645dc7b32','582c5a0ee'];
  const base = new URL('../../../spec/internal/evidence/x16-tools-2026-12-28/',import.meta.url);
  const archived = key=>digest(readFileSync(new URL(key+'.mjs.txt',base)));
  const id=digest(matrix);
  if (compiler==='vite' && !framework && id==='d354ccd8b4028184f03c28646621ee1d4a66390f6d975453a6906a686881685a') {
    hashes['../../scripts/record-host.mjs']=previousCollector;
    return hashes;
  }
  if (compiler==='vite' && !framework && id==='0a36a00cdabe0650804e3c3bdf268011891c57c446c3d52e0d754ca52f24c127') {
    hashes['../../scripts/record-host.mjs']=previousHost;
    return hashes;
  }
  const rspack=compiler==='rspack' && [
    'fd922f0ccd2dc31e5089f72116c25ef086634b4c126aecf3fd6815cb0ab9eea1',
    '91382653c2f1d6a9b87624da9e9f0f31dd2674a55aa799f961631a4519fa3946',
  ].includes(id);
  if (framework && (rspack || (compiler==='vite' && id==='aba03f0946727ded6cf0f7e47765ab19f3735e1fe199acda09c86b8c48bb82fb'))) {
    recordedRenderer(hashes,framework);
    hashes['../../scripts/record-host.mjs']=previousHost;
    if (rspack) hashes['../../src/rspack.mjs']=archived('55c212034-rspack');
    hashes['../../src/frameworks.mjs']=archived('b85e6c684-frameworks');
    return hashes;
  }
  if (id!==inputs[0] || compiler!=='vite') return hashes;
  if (framework) recordedRenderer(hashes,framework);
  hashes['../../scripts/check-record.mjs']=archived(inputs[1]+'-check-record');
  hashes['../../scripts/record-host.mjs']=archived('582c5a0ee-record-host');
  if (framework) hashes['../../src/frameworks.mjs']=archived('d72b0c664-frameworks');
  return hashes;
}

export function verifyMatrix(root,framework,matrix,compiler='vite') {
  assert.ok(['vite','rspack'].includes(compiler));
  const hashes = recordedInputs(framework,matrix,compiler);
  const scenario='SC-HTML-001',version='0.1.0-draft';
  const targets = framework ? combinations.filter(([,bundler])=>bundler===compiler) : combinations;
  const results=targets.map(([platform,bundler])=>{
    const dir=join(root,platform+'-'+bundler);
    const read=name=>readFileSync(join(dir,name));
    const raw=read('result.json');
    const result=JSON.parse(raw);
    const web=platform==='web';
    for (const [key,value] of Object.entries({scenario,version,platform,bundler,mode:'production',renderer:'document'}))
      assert.equal(result[key],value,key);
    assert.equal(result.framework,framework);
    assert.deepEqual(result.hashes,hashes);
    assert.deepEqual(result.files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
    for (const file of result.files) assert.match(file.sha256,/^[a-f0-9]{64}$/);
    if (!web) assert.match(result.native,/^[a-f0-9]{64}$/);
    assert.equal(result.frames.length,expected.length);
    const snapshots=[];
    for (const [i,step] of expected.entries()) {
      const {stage,status,code,enabled,saved,screen,tree}=result.frames[i];
      assert.deepEqual([stage,status,code,enabled,saved],step);
      const nodes=read(stage+'.json'), pixels=read(stage+'.png');
      assert.equal(digest(nodes),tree);
      assert.equal(digest(pixels),screen);
      assert.equal(pixels.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
      verifyObservation(platform,JSON.parse(nodes),step);
      if (web) {
        const ax=read(stage+'.png.txt').toString('utf8');
        assert.ok(ax.includes('link "다시 쓰기"'));
        assert.equal(ax.includes('listitem'),saved);
        if (saved) assert.ok(ax.includes('ListMarker'));
        snapshots.push(digest(ax));
      }
    }
    return {platform,bundler,report:digest(raw),...(web && {snapshots})};
  });
  return {scenario,version,hashes,results,...(framework && {framework})};
}
