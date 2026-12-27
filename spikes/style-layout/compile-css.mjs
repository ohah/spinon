import {
  linkSync, lstatSync, mkdtempSync, readFileSync, rmSync, statSync, unlinkSync, writeFileSync,
} from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join, resolve } from 'node:path';
import { transform } from 'lightningcss';

const here = dirname(fileURLToPath(import.meta.url));
const input = process.argv[2] ?? join(here, 'sample.css');
const output = process.argv[3] ?? join(here, 'styles.json');

function pixels(value, property) {
  const dimension = value?.type === 'length-percentage' ? value.value : null;
  if (dimension?.type !== 'dimension' || dimension.value?.unit !== 'px') {
    throw new Error(`${property}: 이 실험에서는 px 값만 지원합니다`);
  }
  const number = dimension.value.value;
  if (!Number.isFinite(number) || number < 0) {
    throw new Error(`${property}: 0 이상의 유한한 px 값만 지원합니다`);
  }
  return number;
}

function parseDeclaration(declaration, style) {
  const { property, value } = declaration;
  if (declaration.vendorPrefix?.length) throw new Error(`${property}: 접두사가 붙은 선언은 지원하지 않습니다`);
  switch (property) {
    case 'display':
      if (value?.outside !== 'block' || value.inside?.type !== 'flex' || value.inside.vendorPrefix?.length || value.isListItem) {
        throw new Error('display: flex만 지원합니다');
      }
      style.display = 'flex';
      break;
    case 'flex-direction':
      if (!['row', 'column'].includes(value)) throw new Error(`flex-direction: ${value} 미지원`);
      style.flexDirection = value;
      break;
    case 'width':
    case 'height':
      style[property] = pixels(value, property);
      break;
    case 'padding':
      style.padding = Object.fromEntries(
        ['top', 'right', 'bottom', 'left'].map(side => [side, pixels(value[side], `padding-${side}`)]),
      );
      break;
    case 'gap':
      style.gap = { row: pixels(value.row, 'row-gap'), column: pixels(value.column, 'column-gap') };
      break;
    case 'flex-grow':
      if (typeof value !== 'number' || !Number.isFinite(value) || value < 0) throw new Error('flex-grow: 0 이상의 유한한 숫자만 지원합니다');
      style.flexGrow = value;
      break;
    default:
      throw new Error(`${property}: 이 실험에서는 지원하지 않습니다`);
  }
}

function convertRule(rule, styles) {
  if (rule.type !== 'style') throw new Error(`${rule.type}: 이 실험에서는 일반 스타일 규칙만 지원합니다`);
  const { selectors, declarations, rules } = rule.value;
  if (selectors.length !== 1 || selectors[0].length !== 1 || selectors[0][0].type !== 'class') {
    throw new Error('이 실험에서는 단일 클래스 선택자만 지원합니다');
  }
  const name = selectors[0][0].name;
  if (Object.hasOwn(styles, name)) throw new Error(`.${name}: 중복 규칙은 아직 지원하지 않습니다`);
  if (rules.length) throw new Error(`.${name}: 중첩 규칙은 지원하지 않습니다`);
  if (declarations.importantDeclarations.length) throw new Error('!important는 아직 지원하지 않습니다');
  if (!declarations.declarations.length) throw new Error(`.${name}: 선언이 비어 있습니다`);
  const style = {};
  const seen = new Set();
  for (const declaration of declarations.declarations) {
    if (seen.has(declaration.property)) throw new Error(`${declaration.property}: 중복 선언은 지원하지 않습니다`);
    parseDeclaration(declaration, style);
    seen.add(declaration.property);
  }
  styles[name] = style;
  return seen.size;
}

function convert(code) {
  const styles = Object.create(null);
  let rejected;
  let declarations = 0;
  const { warnings } = transform({
    filename: input, code,
    visitor: {
      Rule(rule) {
        // 방문 중에 예외를 던지면 변환기가 모은 경고를 받을 수 없다.
        if (rejected) return;
        try {
          declarations += convertRule(rule, styles);
        } catch (error) {
          const loc = rule.value?.loc;
          const position = loc ? `${loc.line + 1}행 ${loc.column}열 규칙 · ` : '';
          rejected = new Error(position + error.message);
        }
      },
    },
  });
  for (const warning of warnings) process.stderr.write(`Warning: ${JSON.stringify(warning)}\n`);
  if (rejected) throw rejected;
  if (warnings.length) throw new Error(`변환 경고 ${warnings.length}개가 있습니다`);
  if (!declarations) throw new Error('변환할 선언이 없습니다');
  return { styles, declarations };
}

function prepareOutput() {
  if (resolve(input) === resolve(output)) throw new Error('입력 CSS와 출력 JSON 경로는 달라야 합니다');
  const old = lstatSync(output, { bigint: true, throwIfNoEntry: false });
  if (!old) return;
  const source = statSync(input, { bigint: true, throwIfNoEntry: false });
  if (!old.isFile() || old.nlink !== 1n || (source && old.dev === source.dev && old.ino === source.ino)) {
    throw new Error('출력은 입력과 다른 일반 파일이어야 합니다. 링크와 디렉터리는 사용할 수 없습니다');
  }
  unlinkSync(output);
}

// 임시 파일을 다 쓴 뒤에만 출력 이름을 붙인다. 다른 실행이 먼저 만든 결과는 덮어쓰지 않는다.
function publish(data) {
  const dir = mkdtempSync(join(dirname(output), '.spinon-css-'));
  try {
    const temp = join(dir, 'styles.tmp');
    writeFileSync(temp, data, { flag: 'wx' });
    linkSync(temp, output);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

let stage = '경로';
try {
  prepareOutput();
  stage = '입력';
  const code = readFileSync(input);
  stage = 'AST';
  const { styles, declarations } = convert(code);
  stage = '출력';
  publish(`${JSON.stringify({ version: 1, styles }, null, 2)}\n`);
  process.stdout.write(`${output}: ${Object.keys(styles).length}개 클래스 변환, 선언 ${declarations}개, 경고 0개\n`);
} catch (error) {
  if (error instanceof SyntaxError) stage = '구문';
  const position = error.loc ? `${error.loc.line}행 ${error.loc.column}열 · ` : '';
  process.stderr.write(`Error: [${stage}] ${position}${error.message}\n`);
  process.exitCode = 1;
}
