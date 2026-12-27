// 이 모듈은 검사용 자식 프로세스에서만 불러온다. 임시 파일 쓰기가 끊기거나 최종 이름이 먼저 생기는 상황을 만든다.
import fs from 'node:fs';
import { basename } from 'node:path';
import { syncBuiltinESMExports } from 'node:module';

const write = fs.writeFileSync;
fs.writeFileSync = (path, data, options) => {
  if (basename(path) !== 'styles.tmp') return write(path, data, options);
  if (process.env.SPINON_TEST_INTERRUPT === 'collision') {
    write(path, data, options);
    write(process.argv[3], '먼저 쓴 파일', { flag: 'wx' });
    return;
  }
  write(path, Buffer.from(data).subarray(0, 9), options);
  process.stderr.write('임시 파일에 9바이트 기록\n');
  if (process.env.SPINON_TEST_INTERRUPT === 'kill') process.kill(process.pid, 'SIGKILL');
  throw new Error('쓰기 중단 검사');
};
syncBuiltinESMExports();
