// 번들 없이 스타일 위치, 업데이트 복구 상태와 세 표면에서 그린 글자를 다시 확인한다.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { checkUpdate, screenshots } from '../../../tools/ci/update-result.mjs';
import { decodeRgbaPng } from '../../../tools/css-reference/read-png-rgba.mjs';
import { digest } from '../src/graph-files.mjs';

const dir=process.argv[2];
const load=(base,name)=>readFileSync(join(base,name));
const json=(base,name)=>JSON.parse(load(base,name+'.json'));
const bytes=readFileSync(new URL('../../../tests/fixtures/resources/c15/Ahem.ttf',import.meta.url));
const font={id:'spinon:///fonts/4168656d.ttf',sha256:digest(bytes)};
const face='@font-face { font-family: "Ahem"; src: url("./face.ttf") format("truetype"); }';
const scales={web:1,android:2.625,ios:3};

function checkInk(png,platform,expected,control=false) {
  const {width,height,rgba}=decodeRgbaPng(png);
  let longest=0,solid=0;
  for(let y=0;y<height;y++){
    let first=width,last=-1,ink=0;
    for(let x=0,i=y*width*4;x<width;x++,i+=4){
      if(rgba[i]>160&&rgba[i+1]<70&&rgba[i+2]>55&&rgba[i+2]<155&&rgba[i+3]>240){
        first=Math.min(first,x);
        last=x;
        ink++;
      }
    }
    if(!ink)continue;
    const extent=last-first+1;
    longest=Math.max(longest,extent);
    if(ink>=extent*0.92&&Math.abs(extent/scales[platform]-expected)<=2)solid++;
  }
  assert.ok(longest>0);
  const match=Math.abs(longest/scales[platform]-expected)<=2&&solid/scales[platform]>=16;
  assert.equal(match,!control,[platform,expected,longest,solid].join(' '));
}

function checkManifest(base,name,platform,proof,owner,styles){
  const file=load(base,name+'-manifest.json');
  assert.equal(digest(file),proof.manifest);
  const {snapshotId,target,resources,objects,chunks}=JSON.parse(file);
  assert.equal(target.platform,platform);
  assert.equal(chunks.length,proof.chunks);
  if(proof.objects){
    assert.equal(snapshotId,proof.snapshotId);
    assert.deepEqual(Object.fromEntries(resources.map(r=>[r.id,r.objectId])),proof.objects);
  }
  assert.deepEqual(resources.filter(r=>r.kind==='font'),
    [{id:font.id,kind:'font',mediaType:'font/ttf',objectId:'sha256:'+font.sha256}]);
  assert.deepEqual(objects.filter(o=>o.id==='sha256:'+font.sha256),
    [{id:'sha256:'+font.sha256,sizeBytes:bytes.length}]);
  const root=proof.objects?['theme.css']:['base.css','theme.css'];
  const imports={'app.css':root,'theme.css':['spacing.css']};
  const sheets=resources.filter(r=>r.kind==='stylesheet');
  assert.deepEqual(sheets.map(s=>s.id),['app.css',...root,'spacing.css']);
  for(const sheet of sheets){
    const refs=(imports[sheet.id]??[]).map(resourceId=>({kind:'stylesheet-import',resourceId}));
    if(sheet.id===owner)refs.push({kind:'asset-url',resourceId:font.id});
    assert.deepEqual(sheet.references??[],refs);
    assert.equal(sheet.objectId,'sha256:'+styles[sheet.id]);
  }
  for(const c of chunks)assert.ok(!c.resourceIds.includes(font.id));
}

function embedded(bundler,profile){
  const base=join(dir,bundler+'-'+profile);
  const owner=profile==='nested-font'?'theme.css':'app.css';
  const inputs=['app.css','base.css','theme.css','spacing.css'].map(id=>{
    const raw=load(join(base,'project'),id==='app.css'?'App.css':id).toString();
    assert.equal(raw.split(face).length,id===owner?2:1);
    return [id,raw];
  });
  for(const platform of Object.keys(scales)){
    const web=platform==='web';
    const styles=Object.fromEntries(inputs.map(([id,source])=>
      [id,digest(web?source:source.replace(face,'/* '+font.id+' */'))]));
    const first=json(base,platform+'-initial');
    const analysis=json(base,platform+'-analysis');
    const {totals,files}=analysis;
    assert.equal(analysis.platform,platform);
    assert.equal(analysis.mode,'production');
    assert.equal(analysis.bundler,bundler);
    assert.deepEqual(files.filter(f=>f.kind==='font'),
      [{name:web?'face.ttf':font.id,kind:'font',bytes:bytes.length,sha256:font.sha256}]);
    const sheets=files.filter(f=>f.kind==='stylesheet');
    assert.equal(sheets.length,4);
    assert.deepEqual(Object.fromEntries(sheets.map(f=>[f.name,f.sha256])),styles);
    for(const [name,raw] of inputs){
      const file=sheets.find(f=>f.name===name);
      assert.equal(file.bytes,Buffer.byteLength(web?raw:raw.replace(face,'/* '+font.id+' */')));
    }
    assert.deepEqual(totals.font,{count:1,bytes:bytes.length});
    assert.deepEqual(totals.stylesheet,{count:4,bytes:sheets.reduce((n,f)=>n+f.bytes,0)});
    if(!web)checkManifest(base,platform,platform,first,owner,styles);
    for(const stage of web?['initial','tap']:['initial','tap','resumed']){
      const id=platform+'-'+stage;
      const data=json(base,id);
      assert.equal(data.platform,platform);
      assert.equal(data.bundler,bundler);
      assert.equal(data.scale,platform==='android'?scales.android:1);
      assert.deepEqual(data.styleHashes,styles);
      assert.equal(data.css.sha256,styles['app.css']);
      assert.ok(data.chunks>=2);
      const initial=stage==='initial',expected=initial?80:120;
      if(web){
        assert.deepEqual(data.typeface,{loaded:true,width:expected,family:'Ahem'});
        for(const name of [...Object.keys(styles),'face.ttf'])assert.ok(data.fetched.includes('/'+name));
        if(!initial)assert.ok(data.fetched.length>first.fetched.length);
      }else{
        for(const field of ['manifest','binary','payload']){
          assert.match(data[field],/^[a-f0-9]{64}$/);
          assert.equal(data[field],first[field]);
        }
      }
      const {rows}=data;
      for(const label of [initial?'초기 0':'기록 1',initial?'XXXX':'XXXXXX'])assert.ok(rows.some(r=>r.label===label));
      const buttons=rows.filter(r=>r.label==='열기'&&(r.tag==='button'||r.role?.endsWith('Button')));
      assert.equal(buttons.length,1);
      assert.ok(buttons[0].enabled);
      const {x,width,height}=buttons[0].frame;
      for(const [value,want] of [[x,28],[width,264],[height,52]])assert.ok(Math.abs(value/data.scale-want)<=1);
      const png=load(base,id+'.png');
      assert.equal(data.png,digest(png));
      checkInk(png,platform,expected);
    }
  }
}

function update(bundler,platform){
  const base=join(dir,'ota',bundler,platform);
  const data=json(base,'result');
  checkUpdate(base,bundler,platform,data,font);
  // 글꼴 누락, 교체, 재전송과 복구 뒤 이전 문자의 혼입을 별개로 거부해야 한다.
  for(const edit of [
    d=>{delete d.graphs.E.objects[font.id];},
    d=>{d.graphs.C.objects[font.id]=d.graphs.C.objects['app.css'];},
    d=>{d.graphs.F.transfer.changed.push(font.id);},
    d=>{d.graphs.F.transfer.reused--;},
    d=>{d.observations.find(r=>r.name==='recover').rows.push({label:'XXXXXX'});},
    d=>{d.observations.find(r=>r.name==='corrupt-tap').rows.find(r=>r.label==='XXXXXX').label='XXXX';},
  ]){
    const copy=structuredClone(data);
    edit(copy);
    assert.throws(()=>checkUpdate(base,bundler,platform,copy,font),assert.AssertionError);
  }
  for(const [key,graph] of Object.entries(data.graphs)){
    const padding=key==='A'?28:key==='F'?36:44;
    const styles={
      'app.css':data.graphs.A.objects['app.css'].slice(7),
      'theme.css':digest('@import "./spacing.css";\n.title { color: #162b49; }\n/* '+font.id+
        ' */\n.sample { color: #da1066; font-family: "Ahem"; font-size: 20px; line-height: 40px; }'),
      'spacing.css':digest('.page { padding: '+padding+'px; }'),
    };
    checkManifest(base,key,platform,graph,'theme.css',styles);
  }
  for(const stage of screenshots)checkInk(load(base,stage+'.png'),platform,stage.endsWith('-tap')?120:80);
}

const control=join(dir,'../x01-font-2026-12-28/control');
for(const platform of Object.keys(scales)){
  for(const stage of platform==='web'?['initial','tap']:['initial','tap','resumed']){
    checkInk(load(control,platform+'-'+stage+'.png'),platform,stage==='initial'?80:120,true);
  }
}
for(const bundler of ['vite','rspack']){
  for(const profile of ['nested-font','root-font'])embedded(bundler,profile);
  for(const platform of ['android','ios'])update(bundler,platform);
}
console.log('가져온 CSS와 TTF · 내장 및 웹 32장, 서명 앱 84장, 대조군 8장 일치');
