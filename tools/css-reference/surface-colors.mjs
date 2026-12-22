import assert from 'node:assert/strict';

/** `#rrggbb`를 세 숫자로 푼다. */
const rgb = color => [1, 3, 5].map(i => parseInt(color.slice(i, i + 2), 16));

/** 물리 픽셀의 색이 허용 범위 안에서 같은지 확인한다. */
export function hasColor(image, x, y, color, limit = 3) {
  const pixel = image.getPixel(x, y);
  return rgb(color).every((value, i) => Math.abs(pixel[i] - value) <= limit);
}

/**
 * Chrome에서 단색인 곳의 색을 앱 화면과 비교하고 비교한 지점의 수를 반환한다.
 * `expected`는 CSS 픽셀마다 `#rrggbb`를 담은 줄의 목록이다. 색이 바뀌는 곳에서
 * 2px 넘게 떨어진 지점만 비교하므로 배율과 글꼴이 다른 가장자리는 빠진다.
 */
export function compareSolidColors(expected, solid, image, scale, top, label) {
  let compared = 0;
  for (let y = 2; y < expected.length - 2; ++y) {
    for (let x = 2; x < expected[y].length - 2; ++x) {
      const color = expected[y][x];
      if (!solid.includes(color)) continue;
      const near = [-2, 0, 2].flatMap(dy => [-2, 0, 2].map(dx => expected[y + dy][x + dx]));
      if (near.some(other => other !== color)) continue;
      const point = [Math.round((x + 0.5) * scale), top + Math.round((y + 0.5) * scale)];
      assert.ok(hasColor(image, ...point, color), [label, x, y, color].join(' '));
      ++compared;
    }
  }
  return compared;
}
