import {imageMarkup,imageTemplate,changeImage} from './dom/image-input.mjs';
import {namesMarkup,changeNames,namesTemplate} from './dom/names-input.mjs';
import {displayMarkup,displayTemplate} from './dom/display-input.mjs';
import assert from 'node:assert/strict';
import {changeData,dataMarkup,dataTemplate} from './dom/data-input.mjs';
import {isContainerInput,containerTemplate,containerMarkup} from './dom/container-input.mjs';
import {execFileSync} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from './record-host.mjs';
import {simctl} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler,kind,control]=process.argv.slice(2);
assert.ok(control===undefined||(control==='--before-names'&&kind==='attrnames'||control==='--before-families'&&kind==='families'||control==='--before-sheets'&&kind==='sheets'||control==='--before-edit'&&kind==='ruleedit'||control==='--before-declaration'&&kind==='rulestyle'||control==='--before-nested'&&kind==='nestedrules'||control==='--before-image-boxes'&&kind==='imageboxes'||control==='--before-image-dimensions'&&kind==='imagedimensions'||control==='--before-group-fields'&&kind==='groupfields'||control==='--before-element-media'&&kind==='elementmedia'||control==='--before-constructed'&&kind==='constructed')&&bundler==='vite');
assert.ok(dir&&socket&&process.env.SPINON_SIM_DEVICE_SET&&['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
assert.ok(['collections','tokens','text','selectors','layout','events','custom','mixed','order','editing','children','adjacent','descendants','namespaces','htmlns','localnames','attrspace','attrnames','names','owners','precision','clone','attributes','aria','dataset','inputs','inline','computed','indices','sheets','ruleedit','rulestyle','nestedrules','constructed','elementmedia','groupfields','imagedimensions','imageboxes','families','keywords','displays','pixels','batches','containers','containerbox','containerflow','containerauto','containerflex','containercolumn','containergrid','containerline','containerrepeat','containerimplicit','margins','roots','scrollmargin','scrollclip'].includes(kind));
const root=resolve(dir),app=join(root,'app');
mkdirSync(root,{mode:0o700});
mkdirSync(app);
const {PATH,USER,HOME,TMPDIR}=process.env;
const opts={env:{PATH,USER,HOME,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const nested=isContainerInput(kind)||kind==='margins'||kind==='roots'||kind==='scrollmargin'||kind==='scrollclip'||kind==='precision';
const source=readFileSync(new URL('./dom/'+(isContainerInput(kind)?'containers':kind==='scrollclip'?'scrollmargin':kind)+'.js',import.meta.url),'utf8');
const save=(name,data)=>writeFileSync(join(root,name+'.json'),JSON.stringify(data,null,2)+'\n');
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const inline=kind==='inline';
const computed=kind==='computed'||kind==='indices';
const dataset=kind==='dataset';
const names=kind==='names';
const family=kind==='families';
const image=kind==='imagedimensions'||kind==='imageboxes';
const layout=image||kind==='groupfields'||kind==='elementmedia'||kind==='constructed'||kind==='nestedrules'||kind==='rulestyle'||kind==='ruleedit'||kind==='sheets'||family||names||kind==='displays'||kind==='keywords'||nested||dataset||kind==='pixels'||kind==='batches'||kind==='layout'||inline||computed;
const css=readFileSync(new URL(image||family||names||kind==='displays'||kind==='keywords'||nested||dataset||kind==='pixels'||kind==='batches'?'./dom/'+kind+'.css':computed?'./dom/computed.css':layout?'./dom/layout.css':'../examples/record/App.css',import.meta.url),'utf8');
function checkNames(checks) {
  assert.ok(checks.length);
  assert.equal(new Set(checks.map(row=>row[0])).size,checks.length,'비교 항목의 이름이 중복되었습니다');
}
function collect(scale) {
  // 한 배율의 종료 처리가 다음 Chrome의 제어 소켓을 지우지 않게 세션 이름을 분리한다.
  const session='dom-'+randomUUID();
  const agent=(...args)=>execFileSync(process.env.AGENT_BROWSER_BIN||'agent-browser',['--session',session,...args],opts);
  try {
    const flags=layout?['--args','--force-device-scale-factor='+scale]:[];
    agent(...flags,'open','about:blank');
    const html=image?'<style>'+css+'</style>'+imageMarkup:names?'<style>'+css+'</style>'+namesMarkup:kind==='displays'?'<style>'+css+'</style>'+displayMarkup:dataset?'<style>'+css+'</style>'+dataMarkup:nested?'<style>'+css+'</style>'+containerMarkup(kind):layout?'<style>'+css+'</style><main id="app"><div class="page"><div id="box" class="start"></div><div id="hidden"></div><div id="empty"></div></div></main>':'<main id="app"><div></div></main>';
    // about:blank의 기본 호환 모드에서는 클래스와 ID가 대소문자를 무시한다.
    const markup=JSON.stringify('<!doctype html>'+(inline?html.replace('id="box"','id="box" style="height:44px"'):html));
    const mode=agent('eval','document.open();document.write('+markup+');document.close();document.compatMode');
    assert.equal(JSON.parse(mode),'CSS1Compat');
    const change=image?changeImage:names?changeNames:dataset?changeData:inline?'next=>document.getElementById("box").style.height=next?"68px":"44px"':'next=>document.getElementById("box").className=next?"next":"start"';
    const code=layout?'(async()=>{'+source+'\nconst result=await compareDom('+change+');return {browser:navigator.userAgent,checks:result.checks};})()':'(async()=>{'+source+'\nconst result=compareDom();await new Promise(done=>setTimeout(done,20));result.later();return {browser:navigator.userAgent,checks:result.checks};})()';
    const reference=JSON.parse(agent('eval',code));
    checkNames(reference.checks);
    if(layout) {
      reference.scale=JSON.parse(agent('eval','devicePixelRatio'));
      assert.equal(reference.scale,scale);
    }
    save(scale===1?'chrome':'chrome-'+scale,reference);
    return reference;
  } finally {agent('close');}
}
// 묶음 포인터 조회는 보안 컨텍스트에서만 보인다. 앱을 싣지 않은 루프백 페이지에서 수집한다.
async function collectInputs(){
  const page=await browser(file=>file==='index.html'?'<!doctype html><main id="app"></main>':'');
  try {
    const device=await page.start();
    const reference=page.evaluate('(async()=>{'+source+'\nconst result=compareDom();await new Promise(done=>setTimeout(done,20));result.later();return {browser:navigator.userAgent,secure:isSecureContext,mode:document.compatMode,checks:result.checks};})()');
    assert.equal(reference.browser,device.version);
    assert.equal(reference.secure,true);
    assert.equal(reference.mode,'CSS1Compat');
    checkNames(reference.checks);
    save('chrome',reference);
    return reference;
  } finally {page.close();}
}
const base=kind==='inputs'?await collectInputs():collect(1);
const references=layout?{web:base,android:collect(2.625),ios:collect(3)}:null;
writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'}));
writeFileSync(join(app,'App.css'),css);
const raw=readFileSync(new URL(kind==='aria'?'./dom/aria.jsx':inline?'./dom/inline.jsx':layout?'./dom/layout.jsx':'./dom/compare.jsx',import.meta.url),'utf8');
const template=image?imageTemplate(raw):names?namesTemplate(raw):kind==='displays'?displayTemplate(raw):dataset?dataTemplate(raw):nested?containerTemplate(raw,kind):raw;
for(const [platform,id] of [['web'],['android',android],['ios',ios]]){
  const reference=references?.[platform]??base;
  const input=template.replace('// CHECKS',()=>source).replace('/* ORACLE */[]',()=>JSON.stringify(reference.checks));
  writeFileSync(join(app,'App.jsx'),input);
  const web=platform==='web',out=join(root,platform);
  const {data}=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--platform',platform,
    '--bundler',bundler,'--out',out,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']}));
  const load=file=>readFileSync(join(out,file));
  for(const file of data.files) assert.equal(digest(load(file.name)),file.sha256);
  if(platform==='ios') assert.ok(!execFileSync('xcrun',[...simctl,'listapps',id],opts).includes('dev.spinon.preview.'));
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=await host.start();
    if(layout) assert.equal(device.scale,reference.scale);
    save(platform+'-build',{device,bundler,files:data.files,source:digest(source),input:digest(input),...layout&&{css:digest(css)}});
    async function capture(stage,message){
      let rows;
      for(let i=0;i<24;i++){
        await sleep(i?300:600);
        rows=host.observe('문서 확인');
        if(rows.some(r=>r.label===message||r.label?.startsWith('실패'))) break;
      }
      const name=platform+'-'+stage;
      save(name,rows);
      host.capture(join(root,name+'.png'));
      console.log(platform,stage,rows.map(x=>x.label).filter(Boolean).join('|'));
      assert.ok(rows.some(r=>r.label===message));
      const buttons=rows.filter(r=>r.tag==='button'||r.role?.endsWith('Button'));
      assert.equal(buttons.length,1);
      assert.ok(buttons[0].enabled);
      if(kind==='aria') assert.equal(buttons[0].label,stage==='run1'?'다시 검사':'확인 시작');
      return buttons[0].frame;
    }
    let button=await capture('initial','대기');
    for(const n of [1,2]) {
      const {x,y,width,height}=button;
      host.tap(...[x+width/2,y+height/2].map(v=>String(Math.round(v))));
      const expected=control==='--before-image-boxes'&&!web?'실패 Error 숨김 상자와 원본 누락':
        control==='--before-image-dimensions'&&!web?'실패 Error 이미지 크기 누락':
        control==='--before-group-fields'&&!web?'실패 Error 그룹 세부 조회 누락':
        control==='--before-element-media'&&!web?'실패 Error 요소 매체 누락':
        control==='--before-constructed'&&!web?'실패 Error 생성 시트 누락':
        control==='--before-nested'&&!web?'실패 Error 중첩 규칙 누락':
        control==='--before-declaration'&&!web?'실패 Error 규칙 선언 누락':
        control==='--before-edit'&&!web?'실패 Error 규칙 편집 누락':
        control==='--before-sheets'&&!web?'실패 Error styleSheets 누락':
        control==='--before-families'&&!web?'실패 Error 0 ["처음 계산","",null,null]':
        control==='--before-names'&&!web?'실패 Error 한글 이름 InvalidCharacterError':'일치 '+reference.checks.length+' · '+n+'회';
      button=await capture('run'+n,expected);
    }
  } finally {await host.close();}
}
