// 전환의 가운데 화면과 프레임마다 읽은 값을 웹과 두 모바일 환경에서 비교한다.
//   check.mjs <새 폴더> <emulator-번호> <Simulator UDID> <idb 소켓>
//   check.mjs --verify <보관한 폴더>
import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {compareScreens,runScreens,screens,sources} from './screens.mjs';

const project=fileURLToPath(new URL('../../examples/transition',import.meta.url));
const states=['initial','held','played'];
const title='부드럽게 바꾸기';
const pattern=/^(\d+) 회 값 (\d+) (순서대로|뒤섞임) 끝 ([\d.]+)$/;

function verify(root) {
  const report=JSON.parse(readFileSync(join(root,'report.json')));
  assert.deepEqual(report.source,sources(project));
  for(const platform of Object.keys(screens)){
    const run=report[platform];
    const results=run.results.map(text=>{
      const match=pattern.exec(text);
      assert.ok(match,platform+' '+text);
      return {count:Number(match[2]),order:match[3],end:Number(match[4])};
    });
    assert.deepEqual(results.map(r=>[r.order,r.end]),[['순서대로',.2],['순서대로',1],['순서대로',.2]],platform);
    // 0.6초 동안 적어도 20번은 새 값을 그려야 한다. 에뮬레이터의 속도를 성능 기준으로 쓰지 않는다.
    assert.ok(results.every(r=>r.count>=20),platform+' '+run.results);
  }
  const {shots,count,worst}=compareScreens(root,report,states,[144,580]);
  // 가운데 화면은 처음이나 끝과 다르다. 전환 없이 끝으로 건너뛰면 여기서 실패한다.
  for(const [x,y] of [[20,164],[20,220],[20,276],[140,332],[20,444],[20,496]]){
    const colors=states.map(state=>shots[state].getPixel(x,y).join());
    assert.ok(colors[1]!==colors[0]||colors[1]!==colors[2],[x,y,...colors].join(' '));
  }
  console.log('전환 화면 '+count+'점, 채널 최대 차이 '+worst);
  for(const platform of Object.keys(screens))console.log(platform,report[platform].results.join(' | '));
}

async function capture([dir,android,ios,socket]) {
  const root=resolve(dir);
  mkdirSync(root,{mode:0o700});
  const report=await runScreens({root,project,title,android,ios,socket},async app=>{
    const results=[];
    const play=async()=>{
      app.press(title);
      const label=()=>app.labels().find(t=>t?.startsWith((results.length+1)+' 회 '));
      await app.until(label);
      results.push(label());
    };
    await app.until(()=>app.labels().includes('대기'));
    await sleep(1500);
    app.shoot('initial');
    app.press('가운데에서 멈추기');
    await sleep(1500);
    app.shoot('held');
    // 멈춘 전환을 되돌리고 나서 짧은 전환을 세 번 실행한다.
    await app.until(()=>true);
    app.press('가운데에서 멈추기');
    await sleep(600);
    await play();
    await play();
    await play();
    await sleep(900);
    app.shoot('played');
    return results;
  });
  writeFileSync(join(root,'report.json'),JSON.stringify({source:sources(project),...report},null,2)+'\n');
  verify(root);
}

const args=process.argv.slice(2);
if(args[0]==='--verify')verify(args[1]);
else await capture(args);
