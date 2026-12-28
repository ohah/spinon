import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {tmpdir} from 'node:os';
import {join,relative} from 'node:path';
import test from 'node:test';
import {virtualList} from '../src/common.mjs';
import {compile,nameFor} from '../src/bundle.mjs';

const require=createRequire(import.meta.url);
const known=new Map([
  ['spinon/platform.mjs',require.resolve('@spinon/platform')],
  ['spinon/native.mjs',require.resolve('@spinon/platform/native')],
  ['spinon/virtual-list.mjs',virtualList],
  ['spinon/router.mjs',require.resolve('@spinon/router')],
  ...['receiver','vue-router','tanstack','svelte'].map(key=>['spinon/router/'+key+'.mjs',
    join(require.resolve('@spinon/router'),'../'+key+'.mjs')]),
]);

test('모듈 경로와 dist 기준 상대 경로를 대조하고 사용자 파일은 그대로 둔다',()=>{
  const base=join(realpathSync(tmpdir()),'spinon-host-test','app');
  for(const [name,file] of known) {
    assert.equal(nameFor(file,base),name);
    assert.equal(nameFor(relative(join(base,'dist'),file),base),name);
  }
  const local='packages/platform/src/index.mjs';
  assert.equal(nameFor(join(base,local),base),local);
  assert.equal(nameFor('../'+local,base),local);
});

for(const bundler of ['vite','rspack']) {
  test(bundler+'의 플랫폼과 라우터 소스맵은 보고서의 같은 이름과 원본을 사용한다',async t=>{
    const root=realpathSync(mkdtempSync(join(tmpdir(),'spinon-map-host-')));
    t.after(()=>rmSync(root,{recursive:true,force:true}));
    writeFileSync(join(root,'App.jsx'),[
      "import * as platform from '@spinon/platform';",
      "import * as native from '@spinon/platform/native';",
      "import * as list from '@spinon/react/virtual-list';",
      "import * as router from '@spinon/router';",
      'globalThis.example={platform,native,list,router};',
      'export default function App(){return <p>원본 위치</p>}',
    ].join('\n'));
    for (const platform of ['web','android']) {
      const result=await compile(root,platform,'production',bundler,false,'document');
      const map=JSON.parse(result.map);
      for(const [name,file] of known) {
        if(name==='spinon/router/svelte.mjs') continue;
        assert.ok(result.report.modules.includes(name),name);
        const at=map.sources.indexOf(name);
        assert.notEqual(at,-1,name);
        assert.equal(map.sourcesContent[at],readFileSync(file,'utf8'),name);
      }
      assert.ok(!map.sources.some(s=>s.includes('packages/platform/')||s.includes('packages/router/')));
    }
  });
}
