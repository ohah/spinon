import { resolve } from 'node:path';
import { demand, Diagnostic, root, run } from './common.mjs';

// 형식의 전송 한도 안에서만 더 작은 묶음 예산을 허용한다.
const maxWire = 264 * 1024 * 1024;
export function wireBudget(options) {
  const value = options['max-wire-bytes'] ?? String(maxWire);
  demand(/^[1-9]\d{0,8}$/.test(value) && Number(value) <= maxWire, 'USAGE',
    '--max-wire-bytes는 1~'+maxWire+' 사이의 정수여야 합니다.');
  return Number(value);
}

// 서명과 그래프 판정은 설치기와 같은 Rust 구현을 사용한다.
export function localRelease(command, options) {
  const input = command === 'publish-local' ? 'graph' : 'out';
  const paths = command === 'gc-local' ? ['store','targets'] :
    command === 'pack-local' ? ['graph','config','base','out'] : ['store','config','base',input];
  demand(paths.every(key => options[key]?.trim()),'USAGE',
    command+'에는 '+paths.map(key=>'--'+key).join(', ')+' 옵션이 필요합니다.');
  const result = run('cargo',['run','--quiet','--locked','-p','spinon-ota',
    '--features','local-publisher','--bin','spinon-publish','--',command,
    ...paths.map(key => resolve(options[key])),
    ...(command === 'pack-local' ? [String(wireBudget(options))] : []),
    ...(command === 'gc-local' ? [options.apply ? 'apply' : 'preview'] : [])],{cwd:root,timeout:180000});
  return readReport(result);
}

export function readReport(result) {
  let report;
  try { report = JSON.parse(result.out); } catch {
    throw new Diagnostic('TOOLCHAIN','저장소 루트의 Rust 발행 도구 빌드와 실행을 확인하세요.');
  }
  if (result.ok && report.ok === true) return report.data;
  const reason = report.error;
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
  throw new Diagnostic('PROJECT','저장 경로, 대상 설정, 서명과 그래프 파일을 확인하세요.',{reason});
}
