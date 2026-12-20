import assert from 'node:assert/strict';
import test from 'node:test';
import { decodeRgbaPng } from './read-png-rgba.mjs';
import { near, read, runs, sha } from './flex-grid-width-checks.mjs';

const script = read('examples/bootstrap/root-app.js');
const border = [36, 72, 120];
const palette = [
  [255, 255, 64],
  [0, 255, 64],
  [255, 0, 64],
  [0, 0, 64],
];
const matches = (pixel, expected) => expected.every((c, i) => Math.abs(pixel[i] - c) <= 2);

function chrome(proof, reference, state, scale) {
  const name = 'chrome-' + state + '-' + scale + '.png';
  const bytes = proof(name);
  assert.equal(sha(bytes), reference.screens[name]);
  const image = decodeRgbaPng(bytes);
  assert.deepEqual([image.width, image.height], reference.viewport.slice(0, 2).map(v => Math.round(v * scale)));
  return { image, scale, origin: [0, 0], chromeCapture: true };
}

function capture({ proof, input, update }, platform, state) {
  const android = platform === 'android';
  const evidence = state + '/' + platform;
  const report = JSON.parse(proof(evidence + '.json'));
  const bytes = proof(evidence + '.png');
  assert.equal(sha(bytes), report.captureSha256);
  assert.equal(sha(input), report.inputSha256);
  const changed = state === 'changed';
  assert.equal(
    sha(changed ? Buffer.concat([script, Buffer.from('\n'), update]) : script),
    report.sourceSha256,
  );
  for (const field of ['installedSha256', 'bundleSha256']) assert.match(report[field], /^[a-f0-9]{64}$/);
  assert.equal(report.route, 'SPINON_ROOT_HTML_DEFAULT_APP_ROUTE source=index.html');
  assert.match(report.renderer, android ? /backend=Gl .*SwiftShader/ : /backend=Metal /);
  assert.match(report.boot, /BOOT status=pass root_app_marker=ready status=0 layout=ready boxes=32 /);
  assert.match(
    report.draw,
    /status=0 presented boxes=32 .*runtime_image_count=20 image_draw_count=20 runtime_text_count=1 glyph_batch_draw_count=1\b/,
  );
  const token = name => report.boot.split(' ').find(t => t.startsWith(name + '='));
  for (const name of ['generation', 'document_revision', 'environment_revision']) {
    const value = token(name);
    assert.ok(value && report.draw.split(' ').includes(value), name);
  }
  assert.equal(token('document_revision'), 'document_revision=' + (changed ? 3 : 2));
  assert.ok(report.draw.split(' ').includes('render_tree_revision=' + (changed ? 3 : 2)));
  const { scale, origin } = report;
  assert.equal(scale, android ? 2.625 : 3);
  assert.deepEqual(origin, android ? [0, 128] : [0, 186]);
  const image = decodeRgbaPng(bytes);
  assert.deepEqual(report.screen, [image.width, image.height]);
  assert.deepEqual(report.screen, android ? [1080, 2400] : [1206, 2622]);
  return { image, scale, origin, report };
}

// 네 색 모두 파란 채널이 64다. 배경·테두리·패딩과 구분해 실제 그림의 네 변을 찾는다.
function inspect(reference, { image, scale, origin, chromeCapture = false }, state) {
  const [ox, oy] = origin;
  const x = v => ox + Math.floor(v * scale);
  const y = v => oy + Math.floor(v * scale);
  const rgb = (px, py) => Array.from(image.getPixel(px, py)).slice(0, 3);
  const pixel = (a, b) => rgb(x(a), y(b));
  const axis = (from, to, present, expected, extent) => {
    const bands = runs(from, to, present);
    assert.equal(bands.length, 1, JSON.stringify({ bands, expected }));
    near(bands[0][0], expected);
    near(bands[0][1], expected + extent * scale);
    return bands[0];
  };
  const frames = reference[state];
  const result = [];
  for (const [i, { box, natural }] of frames.entries()) {
    if (!natural) continue;
    assert.deepEqual(natural, [24, 16]);
    const [left, top, w, h] = box;
    const inset = [10, 11, 12, 14, 15].includes(i) ? 8 : 0;
    // contain은 정사각형 가운데에 72 × 48px로 맞춘다.
    const space = i === 18 ? 12 : 0;
    const l = left + inset,
      t = top + inset + space,
      width = w - inset * 2,
      height = h - 2 * (inset + space);
    const inside = c => Math.abs(c[2] - 64) <= 2;
    const row = y(t + height / 4),
      col = x(l + width / 4);
    // Chrome 159의 PNG는 좌우와 상하 끝점을 각각 CSS px로 반올림한 뒤 확대한다.
    // 실제 두 화면의 픽셀 경계 비교와 스피논의 배치 좌표는 반올림하지 않는다.
    const edge = chromeCapture ? Math.round : value => value;
    const horizontal = axis(
      x(left - 3),
      x(left + w + 3),
      px => inside(rgb(px, row)),
      ox + edge(l) * scale,
      edge(l + width) - edge(l),
    );
    const vertical = axis(
      y(top - 3),
      y(top + h + 3),
      py => inside(rgb(col, py)),
      oy + edge(t) * scale,
      edge(t + height) - edge(t),
    );
    if (inset) {
      assert.ok(matches(pixel(left + 2, top + 2), border));
      assert.ok(matches(pixel(left + 6, top + 6), [255, 227, 180]));
    }
    for (const [j, color] of palette.entries()) {
      const p = pixel(l + width * (j % 2 ? 0.75 : 0.25), t + height * (j < 2 ? 0.25 : 0.75));
      assert.ok(matches(p, color), JSON.stringify({ i, j, p, color }));
    }
    const edges = [horizontal[0] - ox, horizontal[1] - ox, vertical[0] - oy, vertical[1] - oy];
    if (inset || space) {
      const frame = inset ? border : [255, 227, 180];
      // 2.625배에서는 4px 테두리의 안쪽에 혼합색 한 픽셀이 생긴다.
      // 외곽선과 안쪽 선의 좌표를 따로 검사한다.
      const sides = (start, span, thickness, map, offset, colorAt) => {
        const bands = runs(map(start - 3), map(start + span + 3), p => matches(colorAt(p), frame));
        assert.equal(bands.length, 2, JSON.stringify({ i, bands }));
        const points = bands.flat().map(v => v - offset);
        const expected = [start, start + thickness, start + span - thickness, start + span];
        points.forEach((v, j) => near(v, expected[j] * scale));
        return points;
      };
      const across = inset ? sides(left, w, 4, x, ox, px => rgb(px, row)) : [];
      const down = sides(top, h, space || 4, y, oy, py => rgb(col, py));
      edges.push(...across);
      edges.push(...down);
      for (const dy of [2, h - 2]) assert.ok(matches(pixel(left + w / 2, top + dy), frame));
    }
    result.push(edges);
  }
  assert.equal(result.length, 20);
  const [l, t, w, h] = frames.at(-1).box;
  const after = axis(y(t - 6), y(t + h + 6), py => matches(rgb(x(290), py), border), oy + t * scale, h);
  const bar = axis(x(0), x(340), px => matches(rgb(px, y(t + 3)), border), ox + l * scale, w);
  result.push([bar[0] - ox, bar[1] - ox, after[0] - oy, after[1] - oy]);
  return result;
}

// 첫 그림의 높이가 24px 변한다. 너비도 변하면 같은 줄의 두 그림이 그만큼 밀린다.
export function checkImageRatio({ name, height, ratio, changedRatio, styles, growth = 0 }) {
  const proof = file => read('spec/internal/evidence/' + name + '/' + file);
  const input = read('tests/fixtures/css/c14/' + name + '.html');
  const update = read('tests/fixtures/css/c14/' + name + '-update.js');
  const reference = JSON.parse(read('tests/fixtures/css/references/' + name + '.json'));
  const assets = { proof, input, update };
  test(name + ' 원본을 유지하며 첫 그림의 크기와 뒤따르는 상자 위치를 변경한다', () => {
    assert.equal(reference.inputSha256, sha(input));
    assert.equal(reference.updateSha256, sha(update));
    assert.match(reference.agent, /Chrome\/159\./);
    assert.deepEqual(reference.viewport, [360, 780, 1]);
    assert.equal(reference.initial.length, 29);
    assert.deepEqual(reference.initial[1], { box: [16, 16, 72, height], natural: [24, 16], ratio });
    const expected = structuredClone(reference.initial);
    expected[1].ratio = changedRatio;
    expected[1].box[2] += growth;
    for (const frame of expected.slice(2, 4)) frame.box[0] += growth;
    expected[0].box[3] = expected[1].box[3] = height + 24;
    for (const frame of expected.slice(4)) frame.box[1] += 24;
    assert.deepEqual(reference.changed, expected);
  });

  test(name + ' 여섯 배치에서 동일한 크기·비율 조합을 빠짐없이 비교한다', () => {
    const cases = JSON.parse(read('tests/fixtures/css/references/' + name + '-cases.json'));
    assert.equal(cases.length, styles * 6);
    const keys = rows => rows.map(({ size, ratio }) => JSON.stringify([size, ratio])).sort();
    const samples = keys(cases.filter(c => c.layout === 'block'));
    assert.equal(new Set(samples).size, styles);
    for (const layout of ['flex', 'grid', 'column', 'row-reverse', 'column-reverse']) {
      assert.deepEqual(keys(cases.filter(c => c.layout === layout)), samples);
    }
  });

  for (const platform of ['android', 'ios']) {
    test(name + ' ' + platform + '에서 V8 변경 전후 그림 20개와 다음 막대를 같은 배율의 Chrome 화면과 비교한다', () => {
      const first = capture(assets, platform, 'initial');
      const changed = capture(assets, platform, 'changed');
      assert.notEqual(first.report.bundleSha256, changed.report.bundleSha256);
      function compare(capture, state) {
        const baseline = inspect(reference, chrome(proof, reference, state, capture.scale), state);
        const actual = inspect(reference, capture, state);
        for (const [i, edges] of actual.entries()) {
          assert.equal(edges.length, baseline[i].length);
          edges.forEach((edge, j) => near(edge, baseline[i][j]));
        }
        return actual;
      }
      const a = compare(first, 'initial');
      const b = compare(changed, 'changed');
      for (const [i, edges] of a.entries()) {
        for (const [j, pos] of edges.entries()) {
          const vertical = j === 2 || j === 3 || (j >= 4 && j >= edges.length - 4);
          const shift = (i >= 3 && vertical) || (i === 0 && j === 3);
          const dx = (i === 0 && j === 1) || ((i === 1 || i === 2) && j < 2) ? growth : 0;
          near(b[i][j] - pos, (shift ? 24 : dx) * first.scale);
        }
      }
    });
  }
}
