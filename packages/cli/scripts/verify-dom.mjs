import {imageTemplate} from './dom/image-input.mjs';
import {namesTemplate} from './dom/names-input.mjs';
import {displayTemplate} from './dom/display-input.mjs';
import assert from 'node:assert/strict';
import {dataTemplate} from './dom/data-input.mjs';
import {isContainerInput,containerTemplate} from './dom/container-input.mjs';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../src/graph-files.mjs';

const [dir,kind]=process.argv.slice(2);
const counts={collections:28,tokens:27,text:23,selectors:21,layout:17,events:18,custom:26,mixed:11,order:25,editing:38,children:34,adjacent:31,descendants:26,namespaces:25,htmlns:30,localnames:21,attrspace:28,attrnames:32,names:21,owners:23,precision:30,clone:31,attributes:25,aria:53,dataset:24,inputs:37,inline:27,computed:27,indices:27,sheets:13,ruleedit:15,rulestyle:16,nestedrules:17,constructed:31,elementmedia:19,groupfields:16,imagedimensions:39,imageboxes:12,families:35,keywords:28,displays:19,pixels:21,batches:32,containers:18,containerbox:18,containerflow:18,containerauto:18,containerflex:18,containercolumn:18,containergrid:18,containerline:18,containerrepeat:18,containerimplicit:18,margins:42,roots:37,scrollmargin:42,scrollclip:42};
assert.ok(dir&&Object.hasOwn(counts,kind));
const fixture=file=>readFileSync(new URL('./dom/'+file,import.meta.url),'utf8');
const nested=isContainerInput(kind)||kind==='margins'||kind==='roots'||kind==='scrollmargin'||kind==='scrollclip'||kind==='precision';
const source=fixture((isContainerInput(kind)?'containers':kind==='scrollclip'?'scrollmargin':kind)+'.js');
const computed=kind==='computed'||kind==='indices';
const dataset=kind==='dataset';
const names=kind==='names';
const family=kind==='families';
const image=kind==='imagedimensions'||kind==='imageboxes';
const layout=image||kind==='groupfields'||kind==='elementmedia'||kind==='constructed'||kind==='nestedrules'||kind==='rulestyle'||kind==='ruleedit'||kind==='sheets'||family||names||kind==='displays'||kind==='keywords'||nested||dataset||kind==='pixels'||kind==='batches'||kind==='layout'||kind==='inline'||computed;
const scales={web:1,android:2.625,ios:3};
const baseline={};
for(const bundler of ['vite','rspack']){
  const load=file=>readFileSync(join(dir,bundler,file));
  const json=file=>JSON.parse(load(file+'.json'));
  for(const platform of ['web','android','ios']){
    const scale=layout?scales[platform]:1;
    const reference=json(scale===1?'chrome':'chrome-'+scale);
    assert.match(reference.browser,/HeadlessChrome\/159\./);
    if(kind==='inputs'){
      assert.equal(reference.secure,true);
      assert.equal(reference.mode,'CSS1Compat');
    }
    assert.equal(reference.checks.length,counts[kind]);
    assert.equal(new Set(reference.checks.map(row=>row[0])).size,counts[kind]);
    if(baseline[scale]) assert.deepEqual(reference,baseline[scale]);
    baseline[scale]=reference;
    const raw=fixture(kind==='aria'?'aria.jsx':kind==='inline'?'inline.jsx':layout?'layout.jsx':'compare.jsx');
    const input=(image?imageTemplate(raw):names?namesTemplate(raw):kind==='displays'?displayTemplate(raw):dataset?dataTemplate(raw):nested?containerTemplate(raw,kind):raw).replace('// CHECKS',()=>source)
      .replace('/* ORACLE */[]',()=>JSON.stringify(reference.checks));
    const build=json(platform+'-build');
    if(layout) {
      assert.equal(reference.scale,scale);
      assert.equal(build.device.scale,scale);
    }
    assert.equal(build.bundler,bundler);
    assert.equal(build.source,digest(source));
    assert.equal(build.input,digest(input));
    if(layout) assert.equal(build.css,digest(fixture(image||family||names||kind==='displays'||kind==='keywords'||nested||dataset||kind==='pixels'||kind==='batches'?kind+'.css':computed?'computed.css':'layout.css')));
    assert.equal(build.device.version,{web:reference.browser,android:'17',ios:'iOS 26.2'}[platform]);
    assert.deepEqual(build.files.map(f=>f.name).sort(),['app.js','app.js.map',platform==='web'?'index.html':'shell.html']);
    for(const file of build.files){
      assert.match(file.sha256,/^[a-f0-9]{64}$/);
      assert.ok(Number.isSafeInteger(file.bytes)&&file.bytes>0);
    }
    for(const n of [0,1,2]){
      const name=platform+'-'+(n?'run'+n:'initial');
      const rows=json(name);
      const message=n?'일치 '+counts[kind]+' · '+n+'회':'대기';
      assert.equal(rows.filter(r=>r.label===message).length,1);
      assert.ok(!rows.some(r=>r.label?.includes('실패')));
      const buttons=rows.filter(r=>r.tag==='button'||r.role?.endsWith('Button'));
      assert.equal(buttons.length,1);
      assert.equal(buttons[0].label,kind==='aria'?(n===1?'다시 검사':'확인 시작'):'검사');
      if(kind==='aria'&&platform==='web'){
        const tree=load(name+'.png.txt').toString();
        assert.ok(tree.includes('button "'+buttons[0].label+'"'));
        assert.ok(tree.includes('StaticText "검사"'));
      }
      assert.ok(buttons[0].enabled&&buttons[0].frame.width>0&&buttons[0].frame.height>0);
      assert.equal(load(name+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    }
  }
}
console.log(kind,counts[kind],'항목, 앱 6개, 화면 18개');
