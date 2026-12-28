// 저장한 관찰과 소스맵을 분리한다. 새 번들로 의존성과 해시를 비교해도 OS 실행을 대신하지 않는다.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname,join,resolve } from 'node:path';
import { digest } from '../src/graph-files.mjs';
import { inspectDependencies } from './framework-dependencies.mjs';

const [path,vite,rspack]=process.argv.slice(2);
assert.ok(path && (!!vite===!!rspack));
const root=resolve(path);
const require=createRequire(import.meta.url);
const source='cjs/scheduler.production.js';
const expected=digest(readFileSync(join(dirname(require.resolve('scheduler')),source)));
let cases=0;
for (const [bundler,output] of [['vite',vite],['rspack',rspack]]) {
  for (const platform of ['web','android','ios']) {
    const web=platform==='web',ios=platform==='ios';
    function read(stage) {
      const row=JSON.parse(readFileSync(join(root,bundler,platform+'-'+stage+'.json')));
      assert.deepEqual([row.platform,row.bundler],[platform,bundler]);
      return row;
    }
    const build=read('build');
    assert.equal(build.scheduler,expected);
    assert.deepEqual(build.dependencies.libraries.map(d=>[d.name,d.version]),[
      ['react','19.2.8'],web?['react-dom','19.2.8']:['react-reconciler','0.33.0'],['scheduler','0.27.0'],
    ]);
    assert.deepEqual(build.dependencies.mapped.filter(f=>f.endsWith('/scheduler.production.js')),['vendor/scheduler/'+source]);
    if(output) {
      const load=name=>readFileSync(join(output,platform,name));
      const report=JSON.parse(load('report.json')), map=JSON.parse(load('app.js.map'));
      assert.equal(report.bundler,bundler);
      assert.equal(report.platform,platform);
      assert.deepEqual(report.files,build.files);
      for (const file of build.files) {
        assert.equal(digest(load(file.name)),file.sha256);
        assert.equal(load(file.name).length,file.bytes);
      }
      assert.deepEqual(inspectDependencies('react',report,map),build.dependencies);
      assert.equal(map.sourcesContent[map.sources.indexOf('App.jsx')],
        readFileSync(new URL('./scheduler-input.jsx',import.meta.url),'utf8'));
    }
    function check(stage,label,flags) {
      const {rows}=read(stage);
      function one(name,button) {
        const role=ios?(button?'AXButton':'AXStaticText'):'android.widget.'+(button?'Button':'TextView');
        const found=rows.filter(r=>r.label===name && (web?r.tag===(button?'button':'p'):r.role===role));
        assert.equal(found.length,1,[bundler,platform,stage,name].join(' '));
        assert.ok(found[0].frame.width>0 && found[0].frame.height>0);
        return found[0];
      }
      one('출석 기록');
      one(web?'웹 채널':'모바일 타이머');
      one(label);
      assert.deepEqual(['시작','입력','완료'].map(name=>Number(one(name,true).enabled)).join(''),flags);
      cases++;
    }
    check('initial','준비 입력 0 완료 0','100');
    check('1-pending','전환 중 입력 0 완료 0','010');
    check('1-input','전환 중 입력 1 완료 0','011');
    check('1-done','준비 입력 1 완료 1','100');
    check('2-pending','전환 중 입력 1 완료 1','010');
    check('2-input','전환 중 입력 2 완료 1','011');
    check('2-done','준비 입력 2 완료 2','100');
  }
}
console.log('J03 · 단계',cases,'설치된 scheduler',expected,'빌드 대조',!!vite);
