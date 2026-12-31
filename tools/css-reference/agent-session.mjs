// 준비 중 발생한 오류와 중단 신호도 브라우저와 임시 파일을 정리한 뒤에 전달한다.
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { browserSession } from '../../packages/cli/scripts/browser-session.mjs';

export function cssSession(name, prepare, measure, { timeout = 60_000, maxBuffer = 8 * 1024 * 1024 } = {}) {
  const prefix = 'spinon-' + name;
  const temp = mkdtempSync(join(tmpdir(), prefix + '-'));
  return browserSession(prefix, () => prepare(temp), call => measure(call, temp), [
    () => rmSync(temp, { recursive: true, force: true }),
  ], undefined, { timeout, maxBuffer });
}
