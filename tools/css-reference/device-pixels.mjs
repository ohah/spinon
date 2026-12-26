// 기기에서 찍은 화면을 같은 배율로 띄운 Chrome의 화면과 픽셀 단위로 비교한다.
import assert from 'node:assert/strict';
import { read, sha } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

export const platforms = {
  android: { scale: 2.625, origin: 128, suffix: '-2.625' },
  ios: { scale: 3, origin: 186, suffix: '' },
};

/** 기록과 맞는 기기의 화면과, 같은 배율로 띄운 Chrome의 화면을 읽는다. */
export function loadScreens(proof, platform, state) {
  const { scale, origin, suffix } = platforms[platform];
  const path = proof + state + '/' + platform;
  const report = JSON.parse(read(path + '.json'));
  const png = read(path + '.png');
  assert.equal(report.captureSha256, sha(png));
  assert.equal(report.scale, scale);
  assert.deepEqual(report.origin, [0, origin]);
  const device = decodeRgbaPng(png);
  assert.deepEqual([device.width, device.height], report.screen);
  return { device, chrome: decodeRgbaPng(read(proof + 'chrome-' + state + suffix + '.png')) };
}

/**
 * 글자가 놓인 자리. `state`에는 스크롤한 화면의 이름을 이어 적을 수 있다. iOS는 글꼴이 달라서 `shoot-ios-fonts.mjs`가 같은 글꼴로 배치한 Chrome에서 잰 자리를 쓰고, 다른 기기에서는
 * 문서마다 적은 `areas`를 쓴다.
 */
export function textAreas(proof, platform, state, areas) {
  return platform === 'ios' ? JSON.parse(read(proof + 'chrome-ios-text.json'))[state] : areas;
}

/**
 * `area` 안에서 채널의 차이가 `limit`보다 큰 픽셀을 `[x, y, 차이]`로 모은다. 플랫폼마다 글꼴이 달라서
 * 글자가 있는 `hidden`은 비교하지 않는다. 영역은 CSS px로 쓴 `[왼쪽, 위, 오른쪽, 아래]`이다.
 */
export function differentPixels({ device, chrome }, platform, area, hidden, limit = 3) {
  const { scale, origin } = platforms[platform];
  const px = rect => rect.map(value => Math.round(value * scale));
  const [left, top, right, bottom] = px(area);
  const texts = hidden.map(px);
  const different = [];
  let compared = 0;
  for (let y = top; y < bottom; ++y) {
    for (let x = left; x < right; ++x) {
      if (texts.some(([x0, y0, x1, y1]) => x >= x0 && x < x1 && y >= y0 && y < y1)) continue;
      const [a, b] = [device.getPixel(x, origin + y), chrome.getPixel(x, y)];
      const difference = Math.max(...[0, 1, 2].map(i => Math.abs(a[i] - b[i])));
      ++compared;
      if (difference > limit) different.push([x, y, difference]);
    }
  }
  return { compared, different };
}
