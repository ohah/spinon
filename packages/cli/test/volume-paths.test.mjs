import assert from 'node:assert/strict';
import {cpSync,existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import {project} from '../src/common.mjs';
import {compile} from '../src/bundle.mjs';
import {devCompiler} from '../src/refresh.mjs';

const example=fileURLToPath(new URL('../examples/hot/',import.meta.url));
function folder(t){
  const path=mkdtempSync(join(tmpdir(),'spinon-volume-'));
  t.after(()=>rmSync(path,{recursive:true,force:true}));
  return path;
}

test('한글 프로젝트의 실제 경로와 교체용 소스맵은 파일시스템의 이름을 따른다',async t=>{
  const root=folder(t);
  const composed=join(root,'한글 앱');
  const split=join(root,'한글 앱'.normalize('NFD'));
  cpSync(example,split,{recursive:true});
  const same=existsSync(composed);
  if(!same){
    cpSync(example,composed,{recursive:true});
    const file=join(composed,'App.jsx');
    writeFileSync(file,'// 두 번째 앱\n'+readFileSync(file,'utf8'));
  }
  assert.equal(project(composed)===project(split),same);
  for(const path of [composed,split]){
    const actual=realpathSync.native(path);
    assert.equal(project(path),actual);
    const build=dir=>devCompiler(compile,dir,'android','vite','document')();
    const result=await build(path);
    assert.ok(result.refresh);
    const {sources,sourcesContent}=JSON.parse(result.map);
    assert.equal(sourcesContent[sources.indexOf('App.jsx')],readFileSync(join(path,'App.jsx'),'utf8'));
    assert.equal(sources.filter(s=>s.endsWith('App.jsx')).length,1);
    assert.deepEqual(result.report.files,(await build(actual)).report.files);
  }
});

test('프로젝트 루트가 한글이어도 링크한 진입점을 허용하지 않는다',{skip:process.platform==='win32'},t=>{
  const root=folder(t);
  const dir=join(root,'별도 앱');
  cpSync(example,dir,{recursive:true});
  const entry=join(dir,'App.jsx');
  rmSync(entry);
  symlinkSync(join(example,'App.jsx'),entry);
  assert.throws(()=>project(dir),{code:'PROJECT'});
});
