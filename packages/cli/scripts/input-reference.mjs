// 두 입력 검사 모두 같은 표준 모드의 빈 문서에서 시작한다.
import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {browser} from './record-host.mjs';

export async function inputReference(out,observe) {
  assert.ok(out);
  const page=await browser(file=>file==='index.html'?'<!doctype html><body></body>':'');
  try {
    const {version}=await page.start();
    assert.ok(typeof version==='string'&&version.length>0);
    const data=page.evaluate('('+observe+')()');
    assert.equal(data.userAgent,version);
    assert.equal(data.compat,'CSS1Compat');
    writeFileSync(out,JSON.stringify(data,null,2)+'\n',{flag:'wx'});
  } finally {
    page.close();
  }
}
