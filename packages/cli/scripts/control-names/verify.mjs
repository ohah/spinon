import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {picture} from '../png/input.mjs';

const root=process.argv[2];
const json=(...parts)=>JSON.parse(readFileSync(join(root,...parts)));
const png=(...parts)=>assert.equal(readFileSync(join(root,...parts)).subarray(0,8).toString('hex'),'89504e470d0a1a0a');
const sources={
  'App.jsx':digest(readFileSync(new URL('App.jsx',import.meta.url))),
  'App.css':digest(readFileSync(new URL('App.css',import.meta.url))),
  'image.png':digest(picture(60,40,[27,78,168])),
  'spinon.json':digest(JSON.stringify({schemaVersion:1,entry:'App.jsx',renderer:'document'})),
};
const status=i=>'단계 '+Math.min(i,3)+' 호출 '+Number(i===4);
const names=i=>i===2?['상세 안내','작품','검색어']:['안내 보기','파란 그림','제목 검색'];
const roles={
  android:['android.widget.TextView','android.widget.ImageView','android.widget.EditText','android.widget.Button'],
  ios:['AXLink','AXImage','AXTextField','AXButton'],
};

function web(folder,rows,i){
  const tree=readFileSync(join(root,folder,'web',i+'.png.txt'),'utf8');
  const entries=Array.from(tree.matchAll(/^\s*- (link|image|textbox|button)(?: "([^"]*)")?.*$/gm),
    match=>[match[1],match[2]??'']);
  const [link,image,field]=names(i);
  assert.deepEqual(entries,[['link',link],['image',image],['image',''],['textbox',field],['button','다음']]);
  assert(!tree.includes('[disabled]')&&tree.includes(status(i)));
  assert.deepEqual(rows.map(row=>row.tag),['div','p','a','img','img','input','button']);
  assert.equal(rows[1].label,status(i));
  assert(rows[3].image===60&&rows[4].image===60);
  return [rows[2],rows[3],rows[5],rows[6]];
}

function mobile(folder,platform,rows,i){
  const ios=platform==='ios';
  const ignore=ios?['AXApplication']:['android.widget.FrameLayout','android.widget.LinearLayout','android.view.SurfaceView'];
  const [line,...items]=rows.filter(r=>!ignore.includes(r.role));
  assert.equal(line.role,ios?'AXStaticText':'android.widget.TextView');
  assert.equal(line.label,status(i));
  const old=folder==='before';
  if(old&&i===0){
    assert.deepEqual(items.map(r=>r.role),roles[platform].slice(2));
    assert.deepEqual(items.map(r=>r.label),[ios?'':'제목 검색','다음']);
  }else{
    assert.deepEqual(items.map(r=>r.role),roles[platform]);
    const expected=old&&i===1?['   ','   ','   ']:names(i);
    assert.deepEqual(items.map(r=>r.label),[...expected,'다음']);
  }
  return items;
}

function verify(folder,platform,data){
  assert.equal(data.platform,platform);
  assert.equal(data.bundler,folder==='before'?'vite':folder);
  assert.deepEqual(data.sources,sources);
  assert.match(data.bundle,/^[a-f0-9]{64}$/);
  assert.equal(data.steps.length,5);
  const scale=platform==='android'?2.625:1;
  assert.equal(data.device.scale,platform==='ios'?3:scale);
  const frames=new Map();
  for(const [i,rows] of data.steps.entries()){
    const items=platform==='web'?web(folder,rows,i):mobile(folder,platform,rows,i);
    png(folder,platform,i+'.png');
    let bottom=0;
    for(const [index,{enabled,frame}] of items.entries()){
      const slot=4-items.length+index;
      const {x,y,width,height}=frame;
      assert.equal(enabled,true);
      assert(y>bottom&&Number.isFinite(y));
      bottom=y+height;
      assert(Math.abs(x-24*scale)<=1);
      assert(Math.abs(width-(slot===1?60:260)*scale)<=1);
      assert(Math.abs(height-(slot===1?40:52)*scale)<=1);
      if(frames.has(slot))assert.deepEqual(frame,frames.get(slot));
      frames.set(slot,frame);
    }
  }
}

for(const folder of ['before','vite','rspack']){
  for(const platform of ['web','android','ios']){
    const data=json(folder,platform,'run.json');
    verify(folder,platform,data);
    if(folder!=='before'&&platform!=='web'){
      for(const edit of [
        rows=>{rows.find(r=>r.label==='안내 보기').label='   ';},
        rows=>{rows.find(r=>r.label==='파란 그림').role='other';},
        rows=>{rows.find(r=>r.label==='제목 검색').frame.y+=4;},
        rows=>{rows.push(rows.at(-1));},
      ]){
        const copy=structuredClone(data);
        edit(copy.steps[1]);
        assert.throws(()=>verify(folder,platform,copy),assert.AssertionError);
      }
    }
    console.log(folder,platform,'이름과 링크 호출 5단계 확인');
  }
}
const first=json('first','run.json');
assert.deepEqual(first.sources,sources);
assert.deepEqual(first.steps,[[]]);
png('first','0.png');
for(const ms of [1700,3500,6500]){
  assert.deepEqual(json('first','recheck-'+ms+'.json'),
    [['AXApplication','스피논'],['AXStaticText',status(0)],['AXTextField',''],['AXButton','다음']]);
}
