// 앱이 받은 전환 이벤트와 그 결과로 바뀐 화면을 웹과 두 모바일 환경에서 비교한다.
//   events.mjs <새 폴더> <emulator-번호> <Simulator UDID> <idb 소켓>
//   events.mjs --verify <보관한 폴더>
import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {compareScreens,runScreens,screens,sources} from './screens.mjs';

const project=fileURLToPath(new URL('../../examples/transition-events',import.meta.url));
const states=['initial','done'];
const title='이벤트 기록하기';
const expected=[
  '닫기 toast opacity rse0.2, toast transform rse0.3, 끝 opacity>transform',
  '알림 지움',
  '되돌리기 back background-color rscrse0.4, back width rscrse0.3, 끝 width>background-color',
  '지우기 gone opacity rsc, 끝 없음',
  '분리 true',
  '지연 mark::after margin-left rse0.2, 끝 margin-left',
  '호출 React 2 처리기 2 정상',
];

function verify(root) {
  const report=JSON.parse(readFileSync(join(root,'report.json')));
  assert.deepEqual(report.source,sources(project));
  for(const platform of Object.keys(screens))assert.deepEqual(report[platform].results,expected,platform);
  const {shots,count,worst}=compareScreens(root,report,states,[224,472]);
  // 알림과 지운 상자의 자리를 아래 상자가 채우고 마지막 표시가 오른쪽으로 옮겨 간다.
  const at=(state,x,y)=>shots[state].getPixel(x,y).slice(0,3).join();
  assert.deepEqual([at('initial',300,240),at('done',300,240)],['200,40,40','255,255,255']);
  assert.deepEqual([at('initial',200,408),at('done',200,296)],['227,240,254','8,115,103']);
  console.log('전환 이벤트 '+expected.length+'줄 일치, 화면 '+count+'점, 채널 최대 차이 '+worst);
}

async function capture([dir,android,ios,socket]) {
  const root=resolve(dir);
  mkdirSync(root,{mode:0o700});
  const report=await runScreens({root,project,title,android,ios,socket},async app=>{
    await app.until(()=>app.labels().includes('대기'));
    await sleep(1500);
    app.shoot('initial');
    app.press(title);
    await app.until(()=>app.labels().some(t=>t?.startsWith('호출 ')));
    await sleep(600);
    app.shoot('done');
    // 웹의 조회에는 줄을 모두 이은 부모의 글도 있다.
    const labels=app.labels().filter(t=>expected.some(line=>t?.split(' ')[0]===line.split(' ')[0]));
    return labels.filter(t=>!labels.some(other=>other!==t&&t.includes(other)));
  });
  writeFileSync(join(root,'report.json'),JSON.stringify({source:sources(project),...report},null,2)+'\n');
  verify(root);
}

const args=process.argv.slice(2);
if(args[0]==='--verify')verify(args[1]);
else await capture(args);
