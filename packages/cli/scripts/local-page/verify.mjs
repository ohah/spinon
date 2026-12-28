import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';

const hash=/^[0-9a-f]{64}$/;
const root=process.argv[2];
const values=[['책갈피','한 줄로 읽는 여행 기록'],['수정 안내','<b>표지</b> & 두 번째']];
function pixels(bytes,step,rect,scale,removed) {
  assert.equal(digest(bytes),step.png);
  const im=decodeRgbaPng(bytes);
  const left=Math.round(rect.x*scale),top=Math.round(rect.y*scale);
  const width=Math.round(rect.width*scale);
  const sample=(x,y)=>im.getPixel(left+Math.round(x*scale),top+Math.round(y*scale));
  function color(x,y,rgb) {
    const pixel=sample(x,y);
    for(let i=0;i<3;i++)assert.ok(Math.abs(pixel[i]-rgb[i])<=3,pixel+' / '+rgb);
  }
  if(removed){
    color(10,102,[255,255,255]);
    return null;
  }
  for(const x of [4,rect.width-5]){
    for(const y of [6,72,136])color(x,y,[224,242,254]);
  }
  return [[10,42],[48,75]].map(([start,end])=>{
    const endY=Math.round(end*scale),first=Math.round(start*scale);
    const mask=Buffer.alloc(width*(endY-first));
    let count=0;
    for(let y=first;y<endY;y++)for(let x=0;x<width;x++){
      const [r,g,b,a]=im.getPixel(left+x,top+y);
      if(a===255&&Math.max(r,g,b)<120){count++;mask[(y-first)*width+x]=1;}
    }
    assert.ok(count>50&&count<mask.length/3,step.name+' 잉크 '+count);
    return {count,mask:digest(mask)};
  });
}
function verify(dir,bundler,platform){
  const load=name=>readFileSync(join(dir,bundler,platform,name));
  const data=JSON.parse(load('run.json'));
  const ios=platform==='ios',web=platform==='web';
  assert.equal(data.platform,platform);
  assert.equal(data.bundler,bundler);
  assert.equal(data.complete,true);
  assert.ok(data.files.some(f=>f.name==='app.js'&&hash.test(f.sha256)));
  assert.equal(data.device.scale,web?1:ios?3:2.625);
  if(!web){
    assert.match(data.binary,hash);
    assert.equal(data.inactive,true);
    assert.match(data.device.app,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
    const pids=new Set(data.steps.map(step=>step.pid));
    assert.equal(pids.size,1);
    assert.match(data.steps[0].pid,/^[1-9]\d*$/);
  }
  const order=web?['first','change','remove','restore']:['first','change','resume','remove','restore'];
  assert.deepEqual(data.steps.map(s=>s.name),order);
  const unit=web||ios?1:data.device.scale;
  let tap=null,maxError=0;
  const screens={};
  const close=(a,b)=>{
    maxError=Math.max(maxError,Math.abs(a-b)/unit);
    assert.ok(maxError<=1,a+' / '+b);
  };
  for(const step of data.steps){
    const {name,rows,input}=step;
    const counter={first:0,change:1,resume:1,remove:2,restore:3}[name];
    assert.deepEqual(input,name==='resume'?'resume':tap);
    const header=rows.filter(r=>r.label==='열람 '+counter);
    assert.equal(header.length,1);
    const buttons=rows.filter(r=>r.label==='다음');
    assert.equal(buttons.length,1);
    assert.equal(buttons[0].enabled,true);
    const button=buttons[0].frame;
    tap=[Math.round(button.x+button.width/2),Math.round(button.y+button.height/2)];
    const [title,text]=values[Number(counter===1)];
    const pages=rows.filter(r=>web?r.tag==='iframe':values.some(pair=>r.label?.startsWith(pair[0])));
    const removed=counter===2;
    if(!web){
      const names=rows.map(row=>row.label).filter(label=>label&&label!=='스피논');
      assert.deepEqual(names,removed?['열람 2','다음']:['열람 '+counter,title+' '+text,'다음']);
    }
    assert.equal(pages.length,removed?0:1);
    if(web){
      assert.equal(step.raw.length,pages.length);
      if(!removed){
        const [raw]=step.raw;
        assert.equal(raw.title,title);
        assert.equal(raw.sandbox,'');
        assert.equal(raw.src,null);
        assert.ok(raw.html.includes('<h1>'+title+'</h1>'));
        assert.ok(raw.html.includes(counter===1?'&lt;b&gt;표지&lt;/b&gt; &amp; 두 번째':text));
      }
    }else if(!removed)assert.equal(pages[0].label,title+' '+text);
    const origin=header[0].frame;
    const rect={x:button.x/unit,y:(origin.y+origin.height)/unit,width:button.width/unit};
    close(origin.height,48*unit);
    close(button.height,52*unit);
    close(button.y,(rect.y+(removed?0:144))*unit);
    if(!removed){
      const box=pages[0].frame;
      close(box.x,button.x);close(box.width,button.width);
      close(box.y,origin.y+origin.height);close(box.height,144*unit);
    }
    screens[name]=pixels(load(name+'.png'),step,rect,data.device.scale,removed);
  }
  for(const k of [0,1])assert.notEqual(screens.first[k].mask,screens.change[k].mask);
  assert.deepEqual(screens.first,screens.restore);
  if(!web)assert.deepEqual(screens.change,screens.resume);
  return {bundler,platform,maxError,screens};
}
const summary=[];
for(const b of ['vite','rspack'])for(const p of ['web','android','ios'])summary.push(verify(root,b,p));
if(process.argv[3]==='--evidence'){
  // 고쳐지기 전의 강제 종료와 첫 수정 뒤 남은 중복을 구분한다.
  const initial=join(root,'initial');
  assert.match(readFileSync(join(initial,'crash/crash.txt'),'utf8'),/ViewGroup.dispatchWindowVisibilityChanged/);
  for(const [folder,crash] of [['crash',true],['duplicates',false]]){
    const load=name=>readFileSync(join(initial,folder,name));
    const original=JSON.parse(load('run.json'));
    assert.equal(original.steps.length,crash?3:5);
    const [first,,resume]=original.steps;
    assert.equal(first.pid!==resume.pid,crash);
    assert.ok(resume.rows.some(r=>r.label===(crash?'열람 0':'열람 1')));
    assert.ok(first.rows.some(r=>r.label==='책갈피'));
    assert.ok(first.rows.some(r=>r.label===values[0].join(' ')));
    for(const step of original.steps)assert.equal(step.png,digest(load(step.name+'.png')));
  }
  const repeat=join(root,'repeat');
  for(const b of ['vite','rspack']){
    const original=summary.find(s=>s.bundler===b&&s.platform==='android');
    assert.deepEqual(verify(repeat,b,'android'),original);
    const get=dir=>JSON.parse(readFileSync(join(dir,b,'android/run.json')));
    assert.equal(get(root).binary,get(repeat).binary);
    assert.notEqual(get(root).steps[0].pid,get(repeat).steps[0].pid);
  }
}else assert.equal(process.argv.length,3);
console.log(JSON.stringify(summary,null,2));
