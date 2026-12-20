import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { read, sha } from './flex-grid-width-checks.mjs';

const session = 'spinon-' + randomUUID();
const html = 'tests/fixtures/css/c10/flex-grid-fit-rows.html';
const reference = JSON.parse(read('tests/fixtures/css/references/flex-grid-fit-rows.json'));
const font = read('tests/fixtures/resources/c15/Ahem.ttf');

// 브라우저 CLI가 Node 래퍼일 때는 현재 프로젝트의 Node로 실행할 수 있다.
const wrapper = process.env.AGENT_BROWSER_NODE_WRAPPER;
function run(args, input) {
  const command = wrapper ? process.execPath : 'agent-browser';
  const prefix = wrapper ? [wrapper] : [];
  return execFileSync(command, [...prefix, '--session', session, ...args], {
    input, encoding: 'utf8', maxBuffer: 8 * 1024 * 1024, timeout: 60000,
  });
}

// 고정 좌표를 브라우저에 전달하지 않고 HTML과 글꼴만 사용한다.
async function measure(scenes, data) {
  const face = new FontFace('Ahem', 'url(data:font/ttf;base64,' + data + ')');
  document.fonts.add(await face.load());
  document.body.style.fontFamily = 'Ahem';
  await document.fonts.ready;
  const png = document.querySelector('img').src;
  const rect = element => {
    const {x, y, width, height} = element.getBoundingClientRect();
    return [x, y, width, height];
  };
  const marker = () => {
    const el = document.createElement('i');
    el.style.cssText = 'display:inline-block;width:0;height:0;vertical-align:baseline';
    return el;
  };
  const results = [];
  for (const scene of scenes) {
    document.body.innerHTML = scene.replaceAll('@png', png);
    await Promise.all([...document.images].map(el => el.decode()));
    const nodes = [...document.querySelectorAll('div,img')];
    const frames = nodes.map(rect);
    const tracks = getComputedStyle(document.querySelector('.grid')).gridTemplateRows;
    // 기존 기준값의 글꼴 비율 계산과 독립적으로 0 크기 표식의 위치를 읽는다.
    const baselines = nodes.map(el => {
      if (!el.matches('.label,.text')) return null;
      const first = marker(), last = marker();
      el.prepend(first);
      el.append(last);
      return [rect(first)[1], rect(last)[1]];
    });
    if (JSON.stringify(frames) !== JSON.stringify(nodes.map(rect))) {
      throw new Error('기준선 표식이 배치를 바꾼 입력 ' + results.length);
    }
    results.push({frames, tracks, baselines});
  }
  return {agent: navigator.userAgent, viewport: [innerWidth, innerHeight, devicePixelRatio], results};
}

assert.equal(sha(read(html)), reference.inputSha256);
assert.equal(sha(font), reference.fontSha256);
const scenes = reference.edgeCases.map(entry => entry.scene);
run(['open', 'about:blank']);
try {
  run(['set', 'viewport', '360', '780']);
  run(['open', new URL('../../' + html, import.meta.url).href]);
  run(['snapshot', '-i']);
  const code = '(' + measure + ')(' + JSON.stringify(scenes) + ',' + JSON.stringify(font.toString('base64')) + ')';
  const actual = JSON.parse(run(['eval', '--stdin'], code));
  assert.deepEqual(actual.viewport, reference.viewport);
  assert.equal(actual.results.length, scenes.length);
  for (const [i, result] of actual.results.entries()) {
    const {frames, tracks, baselines} = reference.edgeCases[i];
    assert.deepEqual(result, {frames, tracks, baselines}, '비교 입력 ' + i);
  }
  console.log(actual.agent, scenes.length + '개 입력의 행 높이, 좌표, 기준선 일치');
} finally {
  run(['close']);
}
