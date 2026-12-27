// 변환기 실행과 파일 상태를 입력마다 독립적으로 확인하고 원본 진단을 줄별 JSON으로 남긴다.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  linkSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync,
  rmSync, symlinkSync, writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const home = dirname(fileURLToPath(import.meta.url));
const converter = join(home, 'compile-css.mjs');
const consumer = process.argv[2] && resolve(process.argv[2]);
const base = realpathSync(tmpdir());
const distance = relative(realpathSync(join(home, '../..')), base);
assert.ok(isAbsolute(distance) || distance === '..' || distance.startsWith('..' + sep), '저장소 밖 임시 경로가 필요합니다');
const root = mkdtempSync(join(base, 'spinon-r11-'));
const sample = readFileSync(join(home, 'sample.css'), 'utf8');
const expected = readFileSync(join(home, 'styles.json'), 'utf8');
const sha = data => createHash('sha256').update(data).digest('hex');
// 임의로 생성한 임시 디렉터리 이름만 고정해 두 실행의 기록을 그대로 비교한다.
const record = row => process.stdout.write(JSON.stringify(row)
  .replaceAll(root, '<임시>').replace(/\.spinon-css-[a-zA-Z0-9]{6}\/styles\.tmp/g, '.spinon-css-<임시>/styles.tmp') + '\n');
const execute = (bin, args, env = {}) => {
  const result = spawnSync(bin, args, { cwd: root, encoding: 'utf8', timeout: 15000, env: { ...process.env, ...env } });
  if (result.error) throw result.error;
  const { status, signal, stdout, stderr } = result;
  return { status, signal, stdout, stderr };
};

function paths(name, css) {
  const dir = join(root, name);
  mkdirSync(dir);
  const input = join(dir, 'input.css'), output = join(dir, 'output.json');
  if (css !== undefined) writeFileSync(input, css, { flag: 'wx' });
  return { dir, input, output };
}

function file(path) {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (!stat) return null;
  if (!stat.isFile()) return stat.isSymbolicLink() ? 'link' : 'directory';
  return { bytes: stat.size, sha256: sha(readFileSync(path)) };
}

function compile(name, css, reason) {
  const { input, output } = paths(name, css);
  // 실패한 변환에서 과거에 성공한 자료가 남아 있어도 회귀다.
  writeFileSync(output, expected);
  const result = execute(process.execPath, [converter, input, output]);
  const contents = file(output);
  record({ name, css, ...result, output: contents });
  if (css !== undefined) assert.equal(readFileSync(input, 'utf8'), css);
  assert.equal(result.signal, null);
  if (reason) {
    assert.equal(result.status, 1, name);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, reason, name);
    assert.equal(contents, null, name);
    return result.stderr;
  }
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
  const [classes, declarations] = { sample: [2, 10], fields: [1, 7], names: [2, 2] }[name];
  assert.ok(result.stdout.endsWith(`${classes}개 클래스 변환, 선언 ${declarations}개, 경고 0개\n`));
  return readFileSync(output, 'utf8');
}

function verifyConversion() {
  assert.equal(compile('sample', sample), expected);
  assert.deepEqual(JSON.parse(expected), { version: 1, styles: {
    screen: { display: 'flex', flexDirection: 'column', width: 320, height: 240,
      padding: { top: 16, right: 16, bottom: 16, left: 16 }, gap: { row: 8, column: 8 } },
    card: { display: 'flex', flexDirection: 'row', height: 64, flexGrow: 1 },
  } });
  const fields = compile('fields', '.x{display:flex;flex-direction:row;width:calc(5px + 7px);height:0;padding:2px 4px 6px 8px;gap:5px 10px;flex-grow:1.5}');
  assert.deepEqual(JSON.parse(fields), { version: 1, styles: { x: {
    display: 'flex', flexDirection: 'row', width: 12, height: 0,
    padding: { top: 2, right: 4, bottom: 6, left: 8 }, gap: { row: 5, column: 10 }, flexGrow: 1.5,
  } } });
  const names = compile('names', '.constructor{display:flex}.__proto__{display:flex}');
  assert.deepEqual(Object.keys(JSON.parse(names).styles), ['constructor', '__proto__']);
  const cases = [
    ['mixed', '.ok{display:flex}.bad{display:flex;color:red}', 'color:'],
    ['selector', 'div.x{display:flex}', '단일 클래스'],
    ['multiple', '.x,.y{display:flex}', '단일 클래스'],
    ['nested', '.x{display:flex;.y{height:2px}}', '중첩 규칙'],
    ['class', '.x{width:1px}.x{height:1px}', '중복 규칙'],
    ['duplicate', '.x{width:1px;width:2px}', '중복 선언'],
    ['important', '.x{display:flex!important}', '!important'],
    ['inline', '.x{display:inline-flex}', 'display: flex'],
    ['prefix', '.x{display:-webkit-flex}', 'display: flex'],
    ['direction', '.x{flex-direction:column-reverse}', 'flex-direction:'],
    ['media', '@media print{.x{display:flex}}', 'media:'],
    ['prefixed-grow', '.x{-webkit-flex-grow:1}', '접두사'],
    ['at-import', '@import "base.css";.x{display:flex}', 'import:'],
    ['variable', '.x{width:var(--x)}', 'unparsed:'],
    ['percent', '.x{width:50%}', 'width:'],
    ['unit', '.x{width:10em}', 'width:'],
    ['negative', '.x{height:-1px}', 'height:'],
    ['padding', '.x{padding:-5px}', 'padding-'],
    ['infinite', '.x{width:1e9999px}', '유한한 px'],
    ['grow', '.x{flex-grow:1e1000}', '유한한 숫자'],
    ['unparsed', '.x{width:@@@}', 'unparsed:'],
    ['empty', '.x{}', '선언이 비어'],
    ['no-rule', '/* 빈 문서 */', '변환할 선언'],
  ];
  for (const [name, css, message] of cases) {
    const stderr = compile(name, css, /Error: \[AST\]/);
    assert.ok(stderr.includes(message), stderr);
  }
  compile('parser', '.x { display:flex; broken }', /Error: \[구문\] 1행 \d+열/);
  compile('missing', undefined, /Error: \[입력\].*ENOENT/);
  const stderr = compile('warnings', '.x{display:flex} @unknown foo; @unsupported bar;', /Error: \[AST\].*unknown:/);
  const warnings = stderr.split('\n').filter(line => line.startsWith('Warning: ')).map(line => JSON.parse(line.slice(9)));
  assert.deepEqual(warnings.map(w => [w.value, w.type, w.loc.line, w.loc.column]), [
    ['unknown', 'AtRuleInvalid', 1, 26], ['unsupported', 'AtRuleInvalid', 1, 44],
  ]);
}

function verifyPaths() {
  for (const name of ['same', 'input-link', 'output-link', 'dangling-link', 'hard-link', 'directory', 'parent-link']) {
    const { dir, input, output } = paths(name);
    const original = name === 'input-link' ? output : input;
    writeFileSync(original, sample);
    let destination = output;
    switch (name) {
      case 'same': destination = input; break;
      case 'input-link': symlinkSync(output, input); break;
      case 'output-link': symlinkSync(input, output); break;
      case 'dangling-link': symlinkSync(join(dir, 'missing'), output); break;
      case 'hard-link': linkSync(input, output); break;
      case 'directory': mkdirSync(output); break;
      case 'parent-link':
        symlinkSync(dir, join(dir, 'alias'), 'dir');
        destination = join(dir, 'alias', 'input.css');
        break;
    }
    const before = [file(input), file(destination)];
    const result = execute(process.execPath, [converter, input, destination]);
    const after = [file(input), file(destination)];
    record({ name, ...result, before, after });
    assert.equal(result.status, 1, name);
    assert.match(result.stderr, /Error: \[경로\]/);
    assert.deepEqual(after, before);
    assert.equal(readFileSync(input, 'utf8'), sample);
  }
}

function verifyInterruptedWrites() {
  for (const name of ['error', 'kill']) {
    const { dir, input, output } = paths(name, sample);
    writeFileSync(output, expected);
    const hook = join(home, 'tests', 'interrupt-output.mjs');
    const result = execute(process.execPath, ['--import', hook, converter, input, output], { SPINON_TEST_INTERRUPT: name });
    const pending = readdirSync(dir).filter(entry => entry.startsWith('.spinon-css-'));
    const parts = pending.map(entry => file(join(dir, entry, 'styles.tmp')));
    record({ name, ...result, output: file(output), parts });
    assert.equal(file(output), null);
    assert.match(result.stderr, /임시 파일에 9바이트 기록/);
    if (name === 'kill') {
      assert.equal(result.signal, 'SIGKILL');
      assert.deepEqual(parts, [{ bytes: 9, sha256: sha(expected.slice(0, 9)) }]);
    } else {
      assert.equal(result.status, 1);
      assert.match(result.stderr, /Error: \[출력\].*쓰기 중단 검사/);
      assert.deepEqual(parts, []);
    }
    const retry = execute(process.execPath, [converter, input, output]);
    record({ name: name + '-retry', ...retry, output: file(output) });
    assert.equal(retry.status, 0);
    assert.equal(readFileSync(output, 'utf8'), expected);
  }
}

function verifyCollision() {
  const { dir, input, output } = paths('collision', sample);
  const hook = join(home, 'tests', 'interrupt-output.mjs');
  const result = execute(process.execPath, ['--import', hook, converter, input, output], { SPINON_TEST_INTERRUPT: 'collision' });
  record({ name: 'collision', ...result, output: file(output) });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /Error: \[출력\].*EEXIST/);
  assert.equal(readFileSync(output, 'utf8'), '먼저 쓴 파일');
  assert.deepEqual(readdirSync(dir).sort(), ['input.css', 'output.json']);
}

function verifyConsumer() {
  const unknown = JSON.parse(expected);
  unknown.styles.card.stale = 1;
  for (const [name, contents, error] of [
    ['converted', null, null],
    ['version', expected.replace('"version": 1', '"version": 2'), /지원하지 않는 스타일 버전/],
    ['field', JSON.stringify(unknown), /unknown field/],
    ['truncated', expected.slice(0, 9), /EOF/],
  ]) {
    const input = join(root, 'sample', 'output.json');
    const path = contents === null ? input : join(root, name + '.json');
    if (contents !== null) writeFileSync(path, contents);
    const result = execute(consumer, [path]);
    record({ name, ...result, input: file(path) });
    assert.equal(result.signal, null);
    if (error) {
      assert.notEqual(result.status, 0);
      assert.match(result.stderr, error);
      assert.equal(result.stdout, '');
    } else {
      assert.equal(result.status, 0, result.stderr);
      assert.equal(result.stdout, '노드 1: x=0, y=0, 너비=320, 높이=240\n노드 2: x=16, y=16, 너비=288, 높이=208\n');
    }
  }
}

try {
  const modulePath = realpathSync(fileURLToPath(import.meta.resolve('lightningcss')));
  const version = JSON.parse(readFileSync(join(dirname(modulePath), '..', 'package.json'))).version;
  assert.equal(version, '1.33.0');
  record({ node: process.version, modulePath, version, cwd: process.cwd(), argv: process.argv, converter: file(converter) });
  verifyConversion();
  verifyPaths();
  verifyInterruptedWrites();
  verifyCollision();
  if (consumer) verifyConsumer();
  record({ status: 'pass', rust: Boolean(consumer) });
} finally {
  rmSync(root, { recursive: true, force: true });
}
