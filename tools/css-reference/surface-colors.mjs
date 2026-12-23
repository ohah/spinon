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

/** 상자 안의 한 줄에서 글자의 양쪽에 남은 너비를 CSS px로, gap보다 넓은 틈으로 나눈 덩어리의 열을 물리 픽셀로 구한다. 글자가 없으면 null이다. */
export function inkInLine(image, [left, top, width, height], color, scale, origin, gap = Infinity) {
  const [first, last] = [left * scale + 1, (left + width) * scale - 1].map(Math.round);
  const inked = [];
  for (let x = first; x < last; ++x) {
    for (let y = Math.round(origin + (top + 1) * scale); y < origin + (top + height - 1) * scale; ++y) {
      if (hasColor(image, x, y, color, 40)) continue;
      inked.push(x);
      break;
    }
  }
  if (!inked.length) return null;
  const words = [];
  for (const x of inked) {
    if (words.length && x - words.at(-1)[1] < gap * scale) words.at(-1)[1] = x + 1;
    else words.push([x, x + 1]);
  }
  return {
    left: inked[0] / scale - left,
    right: left + width - (inked.at(-1) + 1) / scale,
    words,
  };
}
