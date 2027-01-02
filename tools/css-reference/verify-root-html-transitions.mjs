// 전환을 멈추고 시각을 직접 정해 기기 속도와 관계없이 같은 순간의 계산값과 상자를 읽는다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { cssSession } from './agent-session.mjs';
import { read, sha } from './flex-grid-width-checks.mjs';

const name = 'root-html-transitions';
const input = read('tests/fixtures/css/c24/' + name + '.json');
const cases = JSON.parse(input);
const referencePath = 'tests/fixtures/css/references/' + name + '.json';

function run(test) {
  document.getAnimations().forEach(animation => animation.cancel());
  document.head.replaceChildren(Object.assign(document.createElement('style'), {
    textContent: 'body{margin:0}p{margin:0}' + test.css,
  }));
  document.body.innerHTML = test.body;
  const born = new Map();
  const flush = () => document.body.getBoundingClientRect().width + getComputedStyle(document.body).opacity;
  flush();
  // 첫 스타일에서는 전환이 시작되지 않는다.
  if (document.getAnimations().length) throw new Error('첫 화면에서 전환이 시작됐습니다');
  const round = value => Math.round(value * 1e4) / 1e4;
  return test.steps.map(step => {
    for (const [animation, start] of born) {
      if (animation.playState === 'idle') { born.delete(animation); continue; }
      const local = step.at - start;
      if (local >= animation.effect.getComputedTiming().endTime) {
        animation.finish();
        born.delete(animation);
      } else animation.currentTime = local;
    }
    flush();
    for (const [id, attribute, value] of step.set ?? []) document.getElementById(id).setAttribute(attribute, value);
    for (const [parent, id] of step.add ?? []) {
      document.getElementById(parent).append(Object.assign(document.createElement('div'), { id }));
    }
    flush();
    for (const animation of document.getAnimations()) {
      if (born.has(animation)) continue;
      animation.pause();
      animation.currentTime = 0;
      born.set(animation, step.at);
    }
    return test.watch.map(key => {
      const [id, pseudo] = key.split('::');
      const element = document.getElementById(id);
      if (!element) return null;
      const style = getComputedStyle(element, pseudo ? '::' + pseudo : null);
      // translate와 rotate, scale은 한 행렬로 합쳐 읽는다.
      const matrix = () => {
        const [translate, rotate, scale] = ['translate', 'rotate', 'scale'].map(p => style.getPropertyValue(p));
        return new DOMMatrix('translate(' + translate.replace(' ', ',') + ') rotate(' + rotate + ') scale(' + scale + ')').toString();
      };
      const values = test.read.map(property => property === 'matrix' ? matrix() : style.getPropertyValue(property));
      if (pseudo) return [null, values];
      // 변환한 요소의 상자에는 변환이 섞여 있어 계산값만 비교한다.
      const isTransformed = ['transform', 'translate', 'rotate', 'scale'].some(p => style.getPropertyValue(p) !== 'none');
      const box = element.getBoundingClientRect();
      return [isTransformed ? null : [box.x, box.y, box.width, box.height].map(round), values];
    });
  });
}

await cssSession(name, dir => {
  const page = join(dir, 'page.html');
  writeFileSync(page, '<!doctype html><html lang="ko"><meta charset="utf-8"><title>전환</title><body></body></html>');
  return ['--allow-file-access', 'open', pathToFileURL(page).href];
}, async call => {
  await call('set', 'viewport', '360', '640');
  const agent = JSON.parse(await call('eval', 'navigator.userAgent')).match(/Chrome\/\d+/)[0];
  assert.equal(agent, 'Chrome/159');
  const results = {};
  for (const test of cases) {
    results[test.name] = JSON.parse(await call('eval', '(' + run.toString() + ')(' + JSON.stringify(test) + ')'));
  }
  const reference = { agent, inputSha256: sha(input), viewport: [360, 640], results };
  if (process.argv.includes('--print')) {
    console.log(JSON.stringify(reference));
  } else {
    assert.deepEqual(reference, JSON.parse(read(referencePath)));
    console.log(agent, '전환 ' + cases.length + '가지의 계산값과 상자 일치');
  }
}, { timeout: 30_000, maxBuffer: 1024 * 1024 });
