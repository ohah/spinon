import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {copyFileSync,cpSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,unlinkSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {buttonCli} from '../guard/links/archive.mjs';
import {originalCli} from '../guard/terminal/archive.mjs';
import {basename,join,resolve} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {projectInfo} from '../../src/common.mjs';
import {compile} from '../../src/bundle.mjs';
import {devCompiler} from '../../src/refresh.mjs';
import {digest} from '../../src/graph-files.mjs';

const args=process.argv.slice(2);
const records=args.at(-1)==='--records-only';
if(records)args.pop();
assert.ok(args.length===1||args.length===3);
const [path,selected,system]=args;
const root=resolve(path),file=fileURLToPath(import.meta.url);
const project=fileURLToPath(new URL('./',import.meta.url));
const compilers=['vite','rspack'],platforms=['web','ios','android'];
// J12의 웹 터치 처리기와 모바일 렌더러를 임시 패키지 트리에만 복원한다.
function originalBuild(temp,platform){
  const main=originalCli(temp);
  if(platform==='web')return main;
  const source=fileURLToPath(new URL('../../../',import.meta.url));
  const tree=join(temp,'archive','packages');
  const react=join(tree,'react');
  const renderer=join(tree,'renderer');
  const saved=new URL('../../../../spec/internal/evidence/u08-labelled-by-2026-12-30/renderer.mjs.txt',import.meta.url);
  assert.equal(digest(readFileSync(saved)),'1590d94a40deb620f85fb19d1b4734cc506a5f71b575a4d44c951d69374272f5');
  assert.ok(lstatSync(react).isSymbolicLink());
  unlinkSync(react);
  cpSync(join(source,'react/src'),join(react,'src'),{recursive:true});
  // 이 기록의 개발 번들은 입력 처리기에 값만 넘기던 React 어댑터를 사용했다.
  const adapter=new URL('./react-817afafbf.mjs.txt',import.meta.url);
  assert.equal(digest(readFileSync(adapter)),'9ae5819391bd03f6061751ad12912c648d6dc84425986b4f35be1c7e4019e80e');
  copyFileSync(adapter,join(react,'src/document.mjs'));
  copyFileSync(join(source,'react/package.json'),join(react,'package.json'));
  symlinkSync(join(source,'react/node_modules'),join(react,'node_modules'),'dir');
  mkdirSync(join(renderer,'src'),{recursive:true});
  copyFileSync(join(source,'renderer/package.json'),join(renderer,'package.json'));
  copyFileSync(saved,join(renderer,'src/document.mjs'));
  const modules=join(react,'src/node_modules/@spinon');
  mkdirSync(modules,{recursive:true});
  symlinkSync(renderer,join(modules,'renderer'),'dir');
  return main;
}
async function rebuild(platform,bundler,taps){
  const archived=basename(root)==='j12-routed-async-2026-12-29';
  const buttons=platform==='web'&&basename(root)==='s08-terminal-async-2026-12-30';
  const temp=archived||buttons?mkdtempSync(join(tmpdir(),'spinon-async-')):null;
  try{
    const cli=temp&&pathToFileURL(buttons?buttonCli(temp):originalBuild(temp,platform));
    const compiler=cli?(await import(new URL('./bundle.mjs',cli))).compile:compile;
    const dev=cli?(await import(new URL('./refresh.mjs',cli))).devCompiler:devCompiler;
    const {report}=await dev(compiler,project,platform,bundler,'document',taps)();
    return report;
  }finally{
    if(temp)rmSync(temp,{recursive:true,force:true});
  }
}
async function verify(bundler,platform){
  const web=platform==='web';
  const dir=join(root,bundler,platform);
  const read=name=>readFileSync(join(dir,name));
  const json=name=>JSON.parse(read(name+'.json'));
  const build=json('build');
  assert.equal(build.platform,platform);
  assert.equal(build.bundler,bundler);
  assert.equal(build.entry,digest(readFileSync(join(project,'App.jsx'))));
  assert.equal(build.css,digest(readFileSync(join(project,'App.css'))));
  if(web)assert.match(build.browser,/HeadlessChrome\/159\./);
  if(!records){
    const taps=web?(projectInfo(project).webButtonTaps??'same-button'):undefined;
    const report=await rebuild(platform,bundler,taps);
    assert.deepEqual(report.files,build.files);
    assert.deepEqual(report.modules.toSorted(),build.modules.toSorted());
  }
  let previous,button;
  for(let i=0;i<5;i++){
    const {rows,scene}=json('stage-'+i);
    const event=json('report-'+i);
    assert.equal(read('stage-'+i+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(scene.platform,platform);
    assert.equal(scene.source,web?'dom':'gpu-submit');
    assert.equal(scene.generation,i<3?1:2);
    assert.ok(Number.isSafeInteger(scene.frame)&&scene.frame>0);
    assert.equal(scene.nodes.length,13);
    const {revision,generation,source,frame,submitUs,sceneKey}=scene;
    const summary={revision,generation,source,frame,count:scene.nodes.length};
    if(!web)Object.assign(summary,{submitUs,sceneKey});
    if(i)summary.prior='STALE';
    assert.deepEqual(event,summary);
    const labels=rows.map(row=>row.label).filter(Boolean);
    const step=Math.min(2,i);
    const orders=['결과 0 대기','결과 1 SRXEMF','결과 2 SRXEMF'];
    const numbers=['번호 없음',...web?['번호 0 1 1','번호 0 1 1']:['번호 5/2 6/2 6/2','번호 10/3 11/3 11/3']];
    assert.deepEqual(labels.filter(v=>v!=='스피논'),['순서 검사',orders[step],numbers[step],'취소 유지','실행']);
    const controls=scene.nodes.filter(n=>n.tag==='button');
    assert.equal(controls.length,1);
    assert.equal(controls[0].disabled,false);
    button??=controls[0].node;
    assert.equal(controls[0].node,button);
    const [left,top]=controls[0].bounds.map(x=>x/(scene.scale||1));
    assert.ok(Math.abs(left-(i<3?20:40))<=0.5);
    assert.ok(Math.abs(top-[176,176,176,196,212][i])<=0.5);
    if(web){
      assert.equal(sceneKey,undefined);
      assert.equal(submitUs,undefined);
    }else{
      assert.equal(scene.scale,platform==='ios'?3:2.625);
      assert.ok(Number.isSafeInteger(submitUs)&&submitUs>=0);
      assert.deepEqual(sceneKey,{generation:1,document:[2,7,12,13,14][i],render:i+2,
        style:Number(i===4),environment:0,intrinsicSize:0,scroll:0,sequence:sceneKey.sequence});
      assert.equal(sceneKey.document,scene.document);
      assert.equal(sceneKey.render,scene.render);
      assert.ok(Number.isSafeInteger(sceneKey.sequence)&&sceneKey.sequence>0);
      if(previous){
        assert.equal(scene.pid,previous.pid);
        assert.ok(sceneKey.sequence>previous.sceneKey.sequence);
      }
    }
    if(previous){
      assert.ok(scene.revision>previous.revision);
      if(!web||i!==3)assert.ok(scene.frame>previous.frame);
    }
    previous=scene;
  }
  assert.deepEqual(json('final'),['결과 2 SRXEMF','취소 유지']);
  assert.equal(json('closed'),'STALE');
  assert.equal(json('mcp'),[platform,previous.revision,13,'nodes',button,'CLI MCP STALE ok'].join(' '));
  console.log(bundler,platform,records?'보관 기록':'재빌드','순서, 변경 번호, CLI·MCP, 종료 확인');
}

if(selected){
  assert.ok(compilers.includes(selected)&&platforms.includes(system));
  await verify(selected,system);
}else{
  for(const bundler of compilers)for(const platform of platforms){
    execFileSync(process.execPath,[file,root,bundler,platform,...(records?['--records-only']:[])],{stdio:'inherit'});
  }
}
