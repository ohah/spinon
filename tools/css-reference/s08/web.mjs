// 고정 기준 파일과 현재 브라우저 결과는 따로 둔다.
import {prepare,observe} from './block-page.mjs';
import {mkdirSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../chromium-session.mjs';

const out=resolve(process.argv[2]);
mkdirSync(out);
const chromiumPath=await findChromiumExecutable();
const {captureResult,browserFlags}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
  await prepare(page,browserVersion);
  for(const deviceScaleFactor of [1,2]){
    const record=await observe(page,deviceScaleFactor);
    writeFileSync(join(out,deviceScaleFactor+'.json'),JSON.stringify(record,null,2)+'\n');
    const png=await page.send('Page.captureScreenshot',{format:'png',fromSurface:true});
    writeFileSync(join(out,deviceScaleFactor+'.png'),Buffer.from(png.data,'base64'));
  }
  return browserVersion;
}});
const sha256=await sha256File(chromiumPath);
writeFileSync(join(out,'browser.json'),JSON.stringify({captureResult,browserFlags,sha256},null,2)+'\n');
console.log(captureResult.product,sha256);
