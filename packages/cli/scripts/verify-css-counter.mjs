import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {compile} from '../src/bundle.mjs';
import {devCompiler} from '../src/refresh.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,selected,platform]=process.argv.slice(2);
const file=fileURLToPath(import.meta.url);
const project=fileURLToPath(new URL('../examples/counter/',import.meta.url));
const root=resolve(dir);
const load=path=>JSON.parse(readFileSync(path));
const bundlers=['vite','rspack'],systems=['web','android','ios'];
if(selected) {
  assert.ok(bundlers.includes(selected)&&systems.includes(platform));
  const build=load(join(root,selected,platform,'build.json'));
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,selected);
  assert.equal(build.css,digest(readFileSync(join(project,'App.css'))));
  assert.equal(build.entry,digest(readFileSync(join(project,'App.jsx'))));
  const {report}=await devCompiler(compile,project,platform,selected,'document')();
  assert.deepEqual(report.files,build.files);
  // Rspack은 정규 이름으로 바꾸기 전의 절대 경로로 정렬한다. 같은 모듈의 중복 횟수도 비교한다.
  assert.deepEqual(report.modules.toSorted(),build.modules.toSorted());
  assert.equal(report.files.filter(x=>x.name.endsWith('.js')).length,1);
  const has=name=>report.modules.some(s=>s.startsWith('vendor/'+name+'/'));
  assert.equal(has('react-dom'),platform==='web');
  assert.equal(has('react-reconciler'),platform!=='web');
  assert.equal(report.modules.includes('spinon/renderer.mjs'),platform!=='web');
} else {
  const stages=['zero','one','two','disabled'];
  const expected=[[0,0,300,148],[20,20,260,32],[20,64,260,64],[20,78,108,36],[156,72,124,48]];
  const bytes=color=>color.map(n=>Math.round(n*255));
  let boxes=0,maxError=0;
  for(const bundler of bundlers) {
    const from=(os,stage)=>load(join(root,bundler,os,stage+'.json'));
    for(const os of systems) {
      execFileSync(process.execPath,[file,root,bundler,os],{stdio:'inherit'});
      const web=os==='web';
      let initial;
      for(const [i,stage] of stages.entries()) {
        const {rows,scene}=from(os,stage);
        const png=readFileSync(join(root,bundler,os,stage+'.png'));
        assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
        const oracle=from('web',stage).rows;
        const count=Math.min(i,2);
        const button=rows.find(r=>web?r.tag==='button':r.role?.endsWith('Button'));
        assert.equal(button.enabled,count<2);
        assert.equal(button.label,count===2?'완료':'추가');
        assert.ok(rows.some(r=>r.label==='내 카운터')&&rows.some(r=>r.label==='횟수 '+count));
        assert.equal(scene.source,web?'dom':'gpu-submit');
        assert.equal(scene.generation,1);
        const nodes=scene.nodes.filter(n=>!['main','#text'].includes(n.tag));
        const identity={pid:scene.pid,app:scene.app,keys:nodes.map(n=>n.node)};
        initial??=identity;
        assert.deepEqual(identity,initial);
        assert.deepEqual(nodes.map(n=>n.tag),['div','p','div','p','button']);
        assert.equal(nodes[4].disabled,count===2);
        const scale=web?1:scene.scale;
        assert.ok(scale>0);
        for(const [j,node] of nodes.entries()){
          const css=oracle[j];
          const {x,y,width,height}=css.frame;
          const rect=[x,y,width,height];
          for(const [k,v] of rect.entries()){
            assert.ok(Math.abs(v-expected[j][k])<0.01);
            const error=Math.abs(node.bounds[k]/scale-v);
            assert.ok(error<(web?0.01:0.51),[bundler,os,stage,j,k,error].join(' '));
            maxError=Math.max(maxError,error);
          }
          boxes++;
          const {display,fontSize,color}=node.computed;
          assert.equal(display,css.display);
          assert.equal(display,j===2?'flex':'block');
          assert.ok(Math.abs(fontSize-parseFloat(css.fontSize))<0.01);
          if(j%2||j===4) assert.ok(Math.abs(fontSize-({1:22,3:20,4:18})[j])<0.01);
          const ink=j===4?[255,255,255]:[22,43,73];
          assert.deepEqual(bytes(color),[...ink,255]);
          assert.equal(css.color,'rgb('+ink.join(', ')+')');
        }
        const fill=[[36,79,202],[5,122,66],[71,85,105]][count];
        assert.equal(oracle[4].background,'rgb('+fill.join(', ')+')');
        assert.deepEqual(bytes(nodes[4].background),[...fill,255]);
        assert.deepEqual(nodes[0].boxModel.padding,[20,20,20,20]);
        assert.deepEqual(nodes[1].boxModel.margin,[0,0,12,0]);
      }
    }
  }
  console.log('개발 빌드 6개, 화면 24단계, 상자',boxes,'개, 최대 좌표 차이',maxError,'CSS px');
}
