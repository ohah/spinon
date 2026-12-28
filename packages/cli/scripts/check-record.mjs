// 전용 가상 기기에서 아홉 HTML 요소를 함께 쓰는 비개발 앱을 확인한다.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { recordInputs } from './html-results.mjs';
import { browser, mobile } from './record-host.mjs';

const [path,output,id,socket] = process.argv.slice(2);
assert.ok(path && output,'빌드 폴더와 새 결과 폴더를 지정하세요.');
const dir = resolve(path), out = resolve(output);
const load = name => readFileSync(join(dir,name));
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const report = JSON.parse(load('report.json'));
const {files,mode,renderer,platform,bundler} = report;
assert.ok(['web','android','ios'].includes(platform));
assert.ok(['vite','rspack'].includes(bundler));
assert.equal(mode,'production');
assert.equal(renderer,'document');
const web = platform==='web';
assert.deepEqual(files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
for (const file of files) {
  const data = load(file.name);
  assert.equal(data.length,file.bytes);
  assert.equal(digest(data),file.sha256);
}
assert.ok(!load('app.js').includes('data-spinon-source'));
const pkg = !web && JSON.parse(load('preview.json'));
const host = web ? await browser(load) : mobile(platform,dir,pkg,id,socket);
mkdirSync(out,{mode:0o700});
const write = (file,data) => writeFileSync(join(out,file),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
const frames = [];
const {framework} = report;
const hashes = recordInputs(framework);
if (framework) {
  assert.equal(bundler,'vite');
  const map = JSON.parse(load('app.js.map'));
  const entry = 'App.'+framework;
  assert.equal(digest(map.sourcesContent[map.sources.indexOf(entry)]),hashes[entry]);
  const page = load(web?'index.html':'shell.html').toString();
  assert.equal(digest(page.slice(page.indexOf('<style>')+7,page.indexOf('</style>'))),hashes['App.css']);
  const match = load('app.js').toString().match(/data:image\/png;base64,([a-zA-Z0-9+/=]+)/);
  assert.equal(digest(Buffer.from(match[1],'base64')),hashes['../../../../assets/spinon-icon-192.png']);
}
const point = ({frame:f}) => [String(Math.round(f.x+f.width/2)),String(Math.round(f.y+f.height/2))];
let device;
async function check(stage,status,code,enabled,saved) {
  await sleep(460);
  let items;
  for (let attempt=0;attempt<6;attempt++) {
    items = host.observe();
    if (items.some(n=>n.label===status)) break;
    await sleep(400);
  }
  write(stage+'.json',items);
  const file = join(out,stage+'.png');
  host.capture(file);
  const one = (label,tag) => {
    const ios = {img:'AXImage',input:'AXTextField',button:'AXButton',p:'AXStaticText',a:'AXLink'};
    const android = {img:'ImageView',input:'EditText',button:'Button',p:'TextView',a:'TextView'};
    const role = platform==='ios' ? ios[tag] : 'android.widget.'+android[tag];
    const found = items.filter(n=>n.label===label && (web ? n.tag===tag : n.role===role));
    assert.equal(found.length,1,stage+' '+label);
    return found[0];
  };
  const input = one('번호','input');
  const button = one('저장','button');
  const link = one('다시 쓰기','a');
  const image = one('스피논','img');
  one(status,'p');
  one('출석 기록','p');
  assert.equal(button.enabled,enabled);
  assert.equal(input.value===code || (!code && [null,'번호'].includes(input.value)),true);
  if (!web) {
    const groups = items.filter(n=>platform==='ios' ? n.role==='AXGroup' && n.roleDescription==='list'
      : n.role==='android.widget.ListView');
    assert.equal(groups.length,Number(saved),stage+' 목록 개수');
    if (saved) {
      const list = groups[0];
      const row = platform==='ios' ? list.rowAtCenter : one('참가자 73','p');
      if (platform==='ios') {
        assert.equal(row.role,'AXStaticText');
        assert.equal(row.label,'참가자 73');
        assert.ok(items.filter(n=>n.label===row.label).length<=1);
      }
      const {x,y,width,height} = row.frame;
      assert.ok(width>0 && height>0 && x>=list.frame.x && y>=list.frame.y);
      assert.ok(x+width<=list.frame.x+list.frame.width && y+height<=list.frame.y+list.frame.height);
    }
  }
  if (!saved) assert.equal(items.some(n=>n.label==='참가자 73'),false);
  if (web) {
    assert.equal(one('저장','span').parent,'button');
    assert.equal(image.image,192);
    assert.ok(items.some(n=>n.tag==='ul' && n.parent==='div'));
    assert.equal(items.some(n=>n.tag==='li' && n.parent==='ul'),saved);
    if (saved) assert.equal(one('참가자 73','p').parent,'li');
  }
  const scale = platform==='android' ? device.scale : 1;
  for (const control of [input,button,link]) {
    const {x,y,width,height} = control.frame;
    assert.ok(width>0 && height>0 && x>=0 && y>=0 &&
      x+width<=device.viewport[0]*scale+1 && y+height<=device.viewport[1]*scale+1);
  }
  assert.ok(Math.abs(button.frame.width/scale-264)<=1 && Math.abs(button.frame.height/scale-52)<=1);
  frames.push({stage,status,code,enabled,saved,screen:digest(readFileSync(file)),tree:digest(readFileSync(join(out,stage+'.json')))});
  return {input,button,link};
}

try {
  device = await host.start();
  const initial = await check('initial','기록 없음','',false,false);
  await host.type(...point(initial.input));
  const typed = await check('typed','입력 73','73',true,false);
  host.tap(...point(typed.button));
  const saved = await check('saved','저장 1회','73',false,true);
  host.tap(...point(saved.button));
  const repeated = await check('repeated','저장 1회','73',false,true);
  host.tap(...point(repeated.link));
  await check('reset','기록 없음','',false,false);
} finally {
  host.close();
}
write('result.json',{scenario:'SC-HTML-001',version:'0.1.0-draft',platform,bundler,mode,renderer,framework,device,files,frames,hashes,
  native:!web ? digest(load(platform==='ios'?'Spinon.app/Spinon':'Spinon.apk')) : null});
console.log(platform,bundler,frames.map(f=>f.stage).join(' → '));
