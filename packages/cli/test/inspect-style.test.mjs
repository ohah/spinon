import {test} from 'node:test';
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {publish,query} from '../src/session.mjs';
import {parseDocumentTree} from '../src/tree.mjs';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
function sample(t){
  let session;
  const dev=publish({platform:'ios',id:'simulator'},'preview',e=>{session=e.session;},process.cwd(),true);
  t.after(()=>dev.close());
  dev.build({files:[{}]});
  const model=[[280,66],[-2,4,6,4],[2,2,2,2],[4,10,8,6]];
  const update=(box=model,sizing='content-box')=>{
    const style=[box,26,[.2,.4,.6,1],'block',sizing,'relative',.75,'visible','auto','clip',-3,'none'];
    const layout=[[3.5,-2,700,165],12,7,[0,.5,1,.5]];
    const nodes=[[1,0,'main',false,null],[2,1,'p',false,layout,null,style],[3,2,'#text',false,null]];
    dev.document(parseDocumentTree(JSON.stringify([42,1,12,[1,1,2.5,[400,810],[0,0],nodes,2]]),'42'));
  };
  update();
  return {session,update};
}

test('조사할 때만 같은 장면의 CSS 픽셀과 네 변의 순서, 색과 키워드를 표시한다',t=>{
  const {session,update}=sample(t);
  const get=options=>query('inspect',{session,...options}).nodes[0];
  const original=get({node:'2'});
  const target=get({node:'2',styles:true});
  assert.deepEqual(target,get({selected:true,styles:true,revision:'1'}));
  const css=target.resolvedStyle;
  assert.ok(css);
  assert.equal(css.width,'260px');
  assert.equal(css.height,'50px');
  assert.equal(css.margin,'-2px 4px 6px');
  assert.equal(css.padding,'4px 10px 8px 6px');
  assert.equal(css['border-width'],'2px');
  assert.equal(css['padding-left'],'6px');
  assert.equal(css['margin-bottom'],'6px');
  assert.equal(css['border-right-width'],'2px');
  assert.equal(css['box-sizing'],'content-box');
  assert.equal(css['font-size'],'26px');
  assert.equal(css['pointer-events'],'none');
  assert.equal(css['z-index'],'-3');
  assert.equal(css.color,'rgb(51, 102, 153)');
  assert.equal(css['background-color'],'rgba(0, 128, 255, 0.5)');
  assert.equal(css.opacity,'0.75');
  assert.equal(css.overflow,'auto clip');
  assert.deepEqual(get({node:'2'}),original);
  assert.ok(!Object.hasOwn(original,'resolvedStyle'));
  assert.equal(get({node:'3',styles:true}).resolvedStyle,null);
  assert.equal(get({node:'1',styles:true}).resolvedStyle,null);
  update(undefined,'border-box');
  assert.equal(get({node:'2',styles:true}).resolvedStyle.width,'280px');
  assert.throws(()=>get({node:'2',revision:'1',styles:true}),{code:'STALE'});
  update(null);
  assert.ok(!Object.hasOwn(get({node:'2',styles:true}).resolvedStyle,'width'));
});

test('CLI는 단일 노드와 선택에만 스타일 보기를 추가한다',t=>{
  const {session}=sample(t);
  const run=(...args)=>JSON.parse(spawnSync(process.execPath,[cli,'inspect',...args,'--session',session,'--json'],
    {encoding:'utf8'}).stdout);
  const target=run('node','2','--styles');
  assert.equal(target.ok,true);
  assert.equal(target.data.nodes[0].resolvedStyle.height,'50px');
  assert.deepEqual(target,run('selected','--styles'));
  assert.equal(run('tree','--styles').error.code,'USAGE');
  assert.equal(run('selected','--styles','--styles').error.code,'USAGE');
  assert.equal(run('node','2','--styles','--revision','19').error.code,'STALE');
});
