// 빈 문서 수집은 배율마다 독립된 세션을 사용한다.
import {browserSession} from './browser-session.mjs';

export function blankBrowser(prefix,scale,observe){
  const flags=scale===undefined?[]:['--args','--force-device-scale-factor='+scale];
  return browserSession(prefix,()=>[...flags,'open','about:blank'],agent=>
    observe(async source=>JSON.parse(await agent('eval',source))));
}
