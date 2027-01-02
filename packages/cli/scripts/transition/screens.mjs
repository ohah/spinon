// 웹의 화면을 기준으로 두 모바일 화면의 색을 같은 위치에서 비교한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

// 기기 화면에서 앱이 시작하는 높이는 픽셀로 적는다.
export const screens={web:{scale:1,origin:0},android:{scale:2.625,origin:128},ios:{scale:3,origin:186}};

export const sources=project=>Object.fromEntries(['App.css','App.jsx'].map(f=>[f,digest(readFileSync(join(project,f)))]));

/** 색이 고른 자리만 고른다. 글자와 비스듬한 가장자리는 글꼴과 배율에 따라 다르다. */
function flatPoints(chrome,[top,bottom]) {
  const points=[];
  for(let y=top;y<bottom;y+=4)for(let x=4;x<340;x+=4){
    const colors=[[0,0],[-3,0],[3,0],[0,-3],[0,3]].map(([dx,dy])=>chrome.getPixel(x+dx,y+dy).join());
    if(new Set(colors).size===1)points.push([x,y]);
  }
  return points;
}

/** `range`는 비교할 세로 범위다. 웹의 화면과 비교한 점의 수, 채널의 최대 차이를 돌려준다. */
export function compareScreens(root,report,states,range) {
  const read=name=>readFileSync(join(root,name));
  assert.match(report.web.device.version,/Chrome\/159\./);
  let count=0,worst=0;
  const shots=Object.fromEntries(states.map(state=>[state,decodeRgbaPng(read('web-'+state+'.png'))]));
  for(const [platform,{scale,origin}] of Object.entries(screens)){
    const run=report[platform];
    assert.equal(run.device.scale,scale,platform);
    for(const state of states)assert.equal(run.images[state],digest(read(platform+'-'+state+'.png')));
    if(platform==='web')continue;
    for(const state of states){
      const screen=decodeRgbaPng(read(platform+'-'+state+'.png'));
      for(const [x,y] of flatPoints(shots[state],range)){
        const expected=shots[state].getPixel(x,y);
        const actual=screen.getPixel(Math.round((x+.5)*scale),origin+Math.round((y+.5)*scale));
        const difference=Math.max(...[0,1,2].map(i=>Math.abs(expected[i]-actual[i])));
        assert.ok(difference<=3,[platform,state,x,y,actual,expected].join(' '));
        worst=Math.max(worst,difference);
        count++;
      }
    }
  }
  return {shots,count,worst};
}

/** 세 환경에서 앱을 차례로 실행하고 `scenario`에 화면을 읽고 누르는 함수를 넘긴다. */
export async function runScreens({root,project,title,android,ios,socket},scenario) {
  const {browser,mobile}=await import('../record-host.mjs');
  const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
  const report={};
  for(const [platform,id] of [['web'],['android',android],['ios',ios]]){
    const out=join(root,'build-'+platform);
    execFileSync(process.execPath,[cli,'build','--project',project,'--platform',platform,'--out',out,'--json'],
      {stdio:['ignore','pipe','inherit']});
    const load=name=>readFileSync(join(out,name));
    const web=platform==='web';
    const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
    try{
      const device=await host.start();
      const images={};
      let rows=[];
      const app={
        labels:()=>rows.map(r=>r.label),
        async until(test){
          for(let i=0;i<40;i++){
            rows=web?host.observe():host.observe(title);
            if(test())return;
            await sleep(200);
          }
          throw new Error(platform+' 화면을 확인하지 못했습니다 '+JSON.stringify(app.labels()));
        },
        press(label){
          const {x,y,width,height}=rows.find(r=>r.label===label&&(r.tag==='button'||r.role?.endsWith('Button'))).frame;
          host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
        },
        shoot(state){
          const file=join(root,platform+'-'+state+'.png');
          host.capture(file);
          images[state]=digest(readFileSync(file));
        },
      };
      const results=await scenario(app);
      report[platform]={device,images,results};
      console.log(platform,JSON.stringify(results));
    }finally{host.close();}
  }
  return report;
}
