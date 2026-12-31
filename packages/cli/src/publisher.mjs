import { resolve } from 'node:path';
import {openPublisher} from './publisher-tool.mjs';
import {failed,maxWire,publisherReport} from './publisher-report.mjs';
import { demand, Diagnostic, root, run } from './common.mjs';

// 형식의 전송 한도 안에서만 더 작은 묶음 예산을 허용한다.
export function wireBudget(options) {
  const value = options['max-wire-bytes'] ?? String(maxWire);
  demand(/^[1-9]\d{0,8}$/.test(value) && Number(value) <= maxWire, 'USAGE',
    '--max-wire-bytes는 1~'+maxWire+' 사이의 정수여야 합니다.');
  return Number(value);
}

// 서명과 그래프 판정은 설치기와 같은 Rust 구현을 사용한다.
export function localRelease(command, options) {
  const measure = command === 'pack-local' && options['dry-run'];
  demand(!measure || options.out === undefined,'USAGE',
    'pack-local에서 --dry-run과 --out은 함께 지정할 수 없습니다.');
  const input = command === 'publish-local' ? 'graph' : 'out';
  const paths = command === 'gc-local' ? ['store','targets'] :
    measure ? ['graph','config','base'] :
    command === 'pack-local' ? ['graph','config','base','out'] : ['store','config','base',input];
  demand(paths.every(key => options[key]?.trim()),'USAGE',
    command+'에는 '+paths.map(key=>'--'+key).join(', ')+' 옵션이 필요합니다.');
  const bounded = command === 'pack-local' ||
    (command === 'publish-local' && options['max-wire-bytes'] !== undefined);
  const limit = bounded ? wireBudget(options) : undefined;
  const operation = measure ? 'measure-local' : command;
  const deadline = performance.now()+180000;
  const tool = openPublisher();
  let result;
  try {
    // 기존 동기 명령의 빌드와 실행이 같은 제한 시간을 나눠 쓴다.
    const timeout = Math.ceil(deadline-performance.now());
    if (timeout<=0) failed('Timeout');
    result = run(tool.binary,[operation,
      ...paths.map(key => resolve(options[key])),
      ...(limit && !measure ? [String(limit)] : []),
      ...(command === 'gc-local' ? [options.apply ? 'apply' : 'preview'] : [])],{cwd:root,timeout,encoding:'buffer'});
  } finally {
    tool.close();
  }
  const report = readReport(result,operation,Boolean(options.apply));
  if (!measure) return report;
  // 사전 검사에서만 끝까지 압축해 한도 초과량을 구한다. 실제 저장은 쓰기 전에 멈춘다.
  const {wireBytes} = report;
  if (wireBytes > limit) {
    const excessBytes = wireBytes - limit;
    throw new Diagnostic('PROJECT','OTA 묶음이 전송량 상한을 '+excessBytes+'바이트 넘습니다.',
      {reason:'Size',wireBytes,maxWireBytes:limit,excessBytes,sizes:report.sizes});
  }
  return {...report,dryRun:true,maxWireBytes:limit,remainingBytes:limit-wireBytes};
}

export function insufficientSpace(){
  return new Diagnostic('PROJECT','OTA 파일을 쓸 저장 공간이 부족합니다. 저장 위치의 여유 공간과 할당량을 확인하세요.',
    {reason:'InsufficientSpace'});
}

export function readReport(result,command,apply=false) {
  const report = publisherReport(result,command,apply);
  if (report.ok) return report.data;
  const reason = report.error;
  if (reason === 'InsufficientSpace') throw insufficientSpace();
  if (reason === 'Size') {
    throw new Diagnostic('PROJECT','OTA 묶음이 전송량 상한을 넘습니다.',{reason});
  }
  if (['Stale','Replay','Busy','Expired'].includes(reason)) {
    throw new Diagnostic('STALE',{
      Stale:'대상 채널과 기준 그래프가 일치하지 않습니다.',
      Replay:'이미 사용한 스냅샷이거나 복구용 순번 이하입니다.',
      Busy:'저장소에 다른 작업이 진행 중입니다.',
      Expired:'복구 승인이 만료됐습니다.',
    }[reason],{reason});
  }
  // 한 오류에 여러 조건이 있으므로 실패한 필드나 경로를 추정해서 출력하지 않는다.
  const message = {
    Incompatible:'업데이트 대상이 맞지 않습니다. 릴리스 형식과 채널, 키 ID, 데이터 버전, 스냅샷과 앱 진입점을 확인하세요.',
    'Graph(Incompatible)':'그래프와 앱 설정의 앱 ID, 플랫폼, 아키텍처, 런타임 ID가 일치하는지 확인하세요.',
    Signature:'릴리스 서명을 검증하지 못했습니다. 설정한 공개 키와 서명한 릴리스 원본을 확인하세요.',
    Integrity:'기준 또는 후보 매니페스트의 원문이 서명한 해시와 일치하는지 확인하세요.',
    'Graph(Integrity)':'객체의 원본 길이와 해시가 매니페스트와 일치하는지 확인하세요.',
  }[reason] ?? '저장 경로, 대상 설정, 서명과 그래프 파일을 확인하세요.';
  throw new Diagnostic('PROJECT',message,{reason});
}
