// 문서가 받는 화면마다 글자와 페이지의 색을 Chrome에서 읽어 기준과 비교한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { verifyBoxes } from './box-baseline-browser.mjs';
import { metas, page, places, preferences, roots } from './color-scheme-samples.mjs';
import { read } from './flex-grid-width-checks.mjs';

const name = 'root-html-color-scheme';
verifyBoxes(name, [], { folder: 'c19', texts: true, scene: 'body *:not(main)', monospace: true, rules: [], tables: {} });

const session = 'spinon-schemes-' + process.pid;
const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', session, ...args],
  { encoding: 'utf8', timeout: 60_000, maxBuffer: 4 * 1024 * 1024 });
const evaluate = expression => JSON.parse(call('eval', expression));

// 페이지의 배경은 `Canvas`의 색으로 읽는다. 요소의 색과 섞이지 않도록 뿌리에 따로 만든 상자에서 잰다.
async function measure(documents, places) {
  const results = [];
  for (const source of documents) {
    const frame = document.createElement('iframe');
    frame.srcdoc = source;
    document.body.append(frame);
    await new Promise(resolve => { frame.onload = resolve; });
    const { contentDocument, contentWindow } = frame;
    const probe = contentDocument.createElement('div');
    probe.style.color = 'Canvas';
    contentDocument.documentElement.append(probe);
    const color = element => contentWindow.getComputedStyle(element).color.match(/\d+/g).map(Number);
    results.push([...places.map(id => color(contentDocument.getElementById(id))), color(probe)]);
    frame.remove();
  }
  return results;
}

try {
  call('open', 'about:blank');
  const agent = evaluate('navigator.userAgent');
  assert.match(agent, /Chrome\/159\./);
  const inputs = metas.flatMap(meta => roots.map(root => ({ meta, root })));
  const rows = preferences.flatMap(preference => {
    call('set', 'media', preference);
    assert.equal(evaluate('matchMedia("(prefers-color-scheme:dark)").matches'), preference === 'dark');
    const colors = evaluate('(' + measure + ')(' + JSON.stringify(inputs.map(({ meta, root }) => page(meta, root))) + ',' + JSON.stringify(places) + ')');
    return inputs.map((input, i) => ({ preference, ...input, html: page(input.meta, input.root), colors: colors[i] }));
  });
  const text = '{"agent":' + JSON.stringify(agent) + ',"places":' + JSON.stringify(places) + ',"rows":[\n'
    + rows.map(row => '  ' + JSON.stringify(row)).join(',\n') + '\n]}\n';
  const [capture] = process.argv.slice(2);
  if (capture) writeFileSync(join(capture, 'color-schemes.json'), text);
  else assert.equal(text, read('tests/fixtures/css/references/color-schemes.json').toString());
  console.log('Chrome 159 · 화면을 고르는 조건', rows.length, '개');
} finally {
  call('close');
}
