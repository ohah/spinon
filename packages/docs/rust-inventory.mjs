// Cargo가 선택한 일반 의존성과 각 패키지의 선언을 비교한다. 바이너리 분석과는 범위가 다르다.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { targets } from '../cli/src/common.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const inventory = new URL('../../spec/internal/0160-mobile-rust.md', import.meta.url);
const profiles = ['c04-runtime-gpu', 'c04-runtime-gpu,ota-preview'];
const registry = 'registry+https://github.com/rust-lang/crates.io-index';

function demand(ok, message) {
  if (!ok) throw Error(message);
}

function origin(folder, pkg) {
  if (pkg.source === registry) return 'crates.io';
  demand(pkg.source === null, '확인하지 않은 Cargo 출처입니다.');
  const path = relative(folder, pkg.manifest_path).split(sep);
  if (path[0] === 'crates' && pkg.name.startsWith('spinon-')) return '스피논';
  demand(path[0] === 'vendor', '확인하지 않은 로컬 패키지입니다.');
  return 'vendor';
}

export function selectedPackages(folder, packages, tree) {
  const byName = new Map();
  for (const pkg of packages) {
    const id = pkg.name + ' v' + pkg.version;
    byName.set(id, byName.has(id) ? null : pkg);
  }
  const selected = new Map();
  for (const line of tree.trimEnd().split(/\r?\n/)) {
    const match = /^([\w-]+ v[\w.+-]+)(?: \(([^\t]+)\))?\t([^\t]*)\t\.(?: \(\*\))?$/.exec(line);
    demand(match, 'Cargo 트리 형식을 확인하세요.');
    const [, id, path, license] = match;
    const pkg = byName.get(id);
    demand(pkg, '이름과 버전으로 패키지를 하나만 찾을 수 있어야 합니다.');
    const source = origin(folder, pkg);
    demand(source === 'crates.io' ? !path : path + sep + 'Cargo.toml' === pkg.manifest_path,
      'Cargo 트리와 패키지의 경로가 다릅니다.');
    demand((pkg.license ?? '') === license && /^[A-Za-z0-9() .+:\/-]*$/.test(license),
      '라이선스 선언이 다르거나 표에 표시할 수 없는 문자가 있습니다.');
    demand(license || source === '스피논', '외부 패키지의 선언을 확인해야 합니다.');
    if (selected.has(id)) continue;
    selected.set(id, { source, license });
  }
  demand([...selected.keys()].some(k => k.startsWith('spinon-ffi v')), '시작 패키지가 없습니다.');
  return selected;
}

function cargo(command, target, args) {
  return execFileSync('cargo', [command, '--locked', '--offline', ...args, target], {
    cwd:root, encoding:'utf8', maxBuffer:16*1024*1024,
  });
}

function snapshot() {
  return [targets.android,targets.ios].flatMap(target => {
    const data = JSON.parse(cargo('metadata', target, ['--format-version','1',
      '--features','spinon-ffi/c04-runtime-gpu,spinon-ffi/ota-preview','--filter-platform']));
    return profiles.map(features => selectedPackages(root,data.packages,cargo('tree',target,[
      '-p','spinon-ffi','--features',features,'--edges','normal,no-proc-macro',
      '--format','{p}\t{l}\t.','--prefix','none','--target',
    ])));
  });
}

export function inventoryTable(columns) {
  demand(columns.length === 4, '두 대상의 일반 앱과 서명 앱이 필요합니다.');
  const ids = Array.from(new Set(columns.flatMap(column=>[...column.keys()]))).sort();
  const rows = ids.map(id => {
    const values=columns.map(column=>column.get(id));
    const {source,license}=values.find(Boolean);
    demand(values.every(v=>!v || v.source === source && v.license === license),
      '조합에 따라 같은 이름과 버전의 출처 또는 선언이 다릅니다.');
    const [name,version]=id.split(' v');
    return '| `'+name+'` | '+version+' | '+source+' | '+(license ? '`'+license+'`' : '미정')+
      ' | '+values.map(v=>v?'포함':'—').join(' | ')+' |';
  });
  return [
    '| 패키지 | 버전 | 출처 | license 선언 | Android | Android OTA | iOS | iOS OTA |',
    '| --- | --- | --- | --- | --- | --- | --- | --- |',
    '| 합계 | '+ids.length+'종 | | | '+columns.map(c=>c.size).join(' | ')+' |',
    ...rows,
  ].join('\n');
}

export function lockHash() {
  return createHash('sha256').update(readFileSync(new URL('../../Cargo.lock', import.meta.url))).digest('hex');
}

function render() {
  return `# 0160 모바일 문서 앱의 Rust 패키지

0.1.0-draft · D08 · [판정 기준](../../plan/d08-rust-inventory.md) · [문서 버전과 원문 고지](../versions.md)

[문서 앱 빌드](../../packages/cli/src/native.mjs)의 일반 의존성 중 Cargo가 선택한 패키지를 이름과 버전별로 표시한다. 같은 패키지를 여러 경로에서 사용해도 한 번만 센다. 선언은 Cargo에 적힌 문자열 그대로다. 스피논 자체의 배포 라이선스는 미정이다.

- Android는 ${targets.android}, iOS는 ${targets.ios}을 대상으로 한다. 일반 앱은 spinon-ffi의 ${profiles[0]}, OTA는 ${profiles[1]} 조합이다. 별도 개발 서버, 설정 저장, 네트워크와 가중 스케줄러 기능은 선택하지 않았다.
- 빌드 전용 패키지, 시험 전용 패키지와 프로시저 매크로는 제외한다. 최종 실행 파일에 남은 코드, 별도로 연결한 V8과 네이티브 라이브러리, JS와 앱 자산은 따로 확인해야 한다. 배포에 필요한 전체 고지와 라이선스 선택은 확정하지 않았다.
- [Cargo.lock](../../Cargo.lock) SHA-256은 \`${lockHash()}\`이다. 저장소에 지정한 Rust와 의존성 캐시가 있는 환경에서 \`node packages/docs/rust-inventory.mjs --check\`로 비교한다. --print는 새 표를 표준 출력에 쓴다.

${inventoryTable(snapshot())}
`;
}

if (import.meta.main) {
  const [flag,...rest]=process.argv.slice(2);
  demand(!rest.length && ['--print','--check'].includes(flag),'--print 또는 --check를 지정하세요.');
  const text=render();
  if (flag==='--print') process.stdout.write(text);
  else {
    demand(readFileSync(inventory,'utf8')===text,'모바일 Rust 의존성 목록이 현재 선언과 다릅니다.');
    console.log('Android·iOS Simulator 일반 및 서명 앱의 Rust 의존성 4종 일치');
  }
}
