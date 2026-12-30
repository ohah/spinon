import assert from "node:assert/strict";
import {setTimeout as sleep} from "node:timers/promises";
import {findChromiumExecutable,runChromiumPage,sha256File} from "../../../../tools/css-reference/chromium-session.mjs";

export async function captureInput(observe) {
  const chromiumPath=await findChromiumExecutable();
  const browserHash=await sha256File(chromiumPath);
  const {captureResult}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
    try {
      const {result,exceptionDetails}=await page.send('Runtime.evaluate',{
        expression:'JSON.stringify(('+observe.toString()+')())',returnByValue:true,
      });
      assert.equal(exceptionDetails,undefined,exceptionDetails?.exception?.description);
      return {product:browserVersion.product,browserHash,observation:JSON.parse(result.value)};
    } finally {
      // Chrome이 종료 응답보다 먼저 연결을 끊기도 한다. 실제 프로세스 종료는 공통 도구가 확인한다.
      try {
        await page.send('Browser.close');
      } catch (error) {
        if (error.message !== 'Chromium DevTools 연결이 닫혔습니다.') throw error;
      } finally {
        await sleep(350);
      }
    }
  }});
  return captureResult;
}
