// 전환의 가운데 화면과 프레임마다 읽은 값을 웹과 두 모바일 환경에서 비교한다.
//   check.mjs <새 폴더> <emulator-번호> <Simulator UDID> <idb 소켓>
//   check.mjs --verify <보관한 폴더>
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

const project=fileURLToPath(new URL('../../examples/transition',import.meta.url));
const source=()=>Object.fromEntries(['App.css','App.jsx'].map(f=>[f,digest(readFileSync(join(project,f)))]));
// 기기 화면에서 앱이 시작하는 높이는 픽셀로 적는다.
const screens={web:{scale:1,origin:0},android:{scale:2.625,origin:128},ios:{scale:3,origin:186}};
const states=['initial','held','played'];
const title='부드럽게 바꾸기';
const pattern=/^(\d+) 회 값 (\d+) (순서대로|뒤섞임) 끝 ([\d.]+)$/;

/** 색이 고른 자리만 고른다. 글자와 비스듬한 가장자리는 글꼴과 배율에 따라 다르다. */
function flatPoints(chrome) {
  const points=[];
  for(let y=144;y<580;y+=4)for(let x=4;x<340;x+=4){
    const colors=[[0,0],[-3,0],[3,0],[0,-3],[0,3]].map(([dx,dy])=>chrome.getPixel(x+dx,y+dy).join());
    if(new Set(colors).size===1)points.push([x,y]);
  }
  return points;
}

function verify(root) {
  const read=(...path)=>readFileSync(join(root,...path));
  const report=JSON.parse(read('report.json'));
  assert.deepEqual(report.source,source());
  assert.match(report.web.device.version,/Chrome\/159\./);
  let count=0,worst=0;
  const shots=Object.fromEntries(states.map(state=>[state,decodeRgbaPng(read('web-'+state+'.png'))]));
  for(const [platform,{scale,origin}] of Object.entries(screens)){
    const run=report[platform];
    assert.equal(run.device.scale,scale,platform);
    for(const state of states)assert.equal(run.images[state],digest(read(platform+'-'+state+'.png')));
    const results=run.results.map(text=>{
      const match=pattern.exec(text);
      assert.ok(match,platform+' '+text);
      return {count:Number(match[2]),order:match[3],end:Number(match[4])};
    });
    assert.deepEqual(results.map(r=>[r.order,r.end]),[['순서대로',.2],['순서대로',1],['순서대로',.2]],platform);
    // 0.6초 동안 적어도 20번은 새 값을 그려야 한다. 에뮬레이터의 속도를 성능 기준으로 쓰지 않는다.
    assert.ok(results.every(r=>r.count>=20),platform+' '+run.results);
    if(platform==='web')continue;
    for(const state of states){
      const screen=decodeRgbaPng(read(platform+'-'+state+'.png'));
      for(const [x,y] of flatPoints(shots[state])){
        const expected=shots[state].getPixel(x,y);
        const actual=screen.getPixel(Math.round((x+.5)*scale),origin+Math.round((y+.5)*scale));
        const difference=Math.max(...[0,1,2].map(i=>Math.abs(expected[i]-actual[i])));
        assert.ok(difference<=3,[platform,state,x,y,actual,expected].join(' '));
        worst=Math.max(worst,difference);
        count++;
      }
    }
  }
  // 가운데 화면은 처음이나 끝과 다르다. 전환 없이 끝으로 건너뛰면 여기서 실패한다.
  for(const [x,y] of [[20,164],[20,220],[20,276],[140,332],[20,444],[20,496]]){
    const colors=states.map(state=>shots[state].getPixel(x,y).join());
    assert.ok(colors[1]!==colors[0]||colors[1]!==colors[2],[x,y,...colors].join(' '));
  }
  console.log('전환 화면 '+count+'점, 채널 최대 차이 '+worst);
  for(const platform of Object.keys(screens))console.log(platform,report[platform].results.join(' | '));
}

async function capture([dir,android,ios,socket]) {
  const {browser,mobile}=await import('../record-host.mjs');
  const root=resolve(dir);
  mkdirSync(root,{mode:0o700});
  const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
  const report={source:source()};
  for(const [platform,id] of [['web'],['android',android],['ios',ios]]){
    const out=join(root,'build-'+platform);
    execFileSync(process.execPath,[cli,'build','--project',project,'--platform',platform,'--out',out,'--json'],
      {stdio:['ignore','pipe','inherit']});
    const load=name=>readFileSync(join(out,name));
    const web=platform==='web';
    const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
    try{
      const device=await host.start();
      const images={},results=[];
      let rows;
      const until=async test=>{
        for(let i=0;i<40;i++){
          rows=web?host.observe():host.observe(title);
          if(test())return;
          await sleep(200);
        }
        throw new Error(platform+' 화면을 확인하지 못했습니다 '+JSON.stringify(rows.map(r=>r.label)));
      };
      const press=label=>{
        const {x,y,width,height}=rows.find(r=>r.label===label&&(r.tag==='button'||r.role?.endsWith('Button'))).frame;
        host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
      };
      const shoot=state=>{
        const file=join(root,platform+'-'+state+'.png');
        host.capture(file);
        images[state]=digest(readFileSync(file));
      };
      const play=async()=>{
        press(title);
        const label=()=>rows.map(r=>r.label).find(t=>t?.startsWith((results.length+1)+' 회 '));
        await until(label);
        results.push(label());
      };
      await until(()=>rows.some(r=>r.label==='대기'));
      await sleep(1500);
      shoot('initial');
      press('가운데에서 멈추기');
      await sleep(1500);
      shoot('held');
      // 멈춘 전환을 되돌리고 나서 짧은 전환을 세 번 실행한다.
      await until(()=>true);
      press('가운데에서 멈추기');
      await sleep(600);
      await play();
      await play();
      await play();
      await sleep(900);
      shoot('played');
      report[platform]={device,images,results};
      console.log(platform,JSON.stringify(results));
    }finally{host.close();}
  }
  writeFileSync(join(root,'report.json'),JSON.stringify(report,null,2)+'\n');
  verify(root);
}

const args=process.argv.slice(2);
if(args[0]==='--verify')verify(args[1]);
else await capture(args);
