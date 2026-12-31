// 기준 수집은 모두 같은 표준 모드의 빈 문서에서 시작한다.
import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {browser} from './record-host.mjs';

export async function inputReference(out,observe) {
  assert.ok(out);
  const page=await browser(file=>file==='index.html'?'<!doctype html><body></body>':'');
  try {
    const {version}=await page.start();
    assert.ok(typeof version==='string'&&version.length>0);
    // JS 문자열의 짝 없는 서로게이트도 CLI를 지날 때 손실되지 않도록 문서 안에서 직렬화한다.
    const result=page.evaluate('({payload:JSON.stringify(('+observe+')())})');
    // 기존 agent-browser 출력과 같은 키 순서로 저장하되 배열의 관찰 순서는 그대로 둔다.
    const data=JSON.parse(result.payload,(_,value)=>{
      if(!value||typeof value!=='object'||Array.isArray(value))return value;
      return Object.fromEntries(Object.keys(value).sort().map(key=>[key,value[key]]));
    });
    assert.equal(data.userAgent,version);
    assert.equal(data.compat,'CSS1Compat');
    writeFileSync(out,JSON.stringify(data,null,2)+'\n',{flag:'wx'});
  } finally {
    page.close();
  }
}
