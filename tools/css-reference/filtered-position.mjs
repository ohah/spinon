// Rust의 고정 입력을 그대로 사용한다. DOM 검색 대상과 CSS가 바꾼 상자를 따로 관찰한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {findChromiumExecutable,runChromiumPage,sha256File} from './chromium-session.mjs';

const source=readFileSync(new URL('../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/filtered_position.rs',import.meta.url),'utf8');
const html=source.match(/const PAGE: &str = r#"([\s\S]+?)"#;/)[1];
const font=new URL('../../tests/fixtures/resources/c15/Ahem.ttf',import.meta.url);
const fontSha256=await sha256File(font);
const chromiumPath=await findChromiumExecutable();
const sha256=await sha256File(chromiumPath);
const {captureResult}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
  await page.send('Page.enable');
  await page.send('Emulation.setDeviceMetricsOverride',{width:320,height:480,deviceScaleFactor:1,mobile:true});
  await page.send('Page.navigate',{url:'data:text/html;charset=utf-8,'+encodeURIComponent(html)});
  const {result,exceptionDetails}=await page.send('Runtime.evaluate',{awaitPromise:true,returnByValue:true,
    expression:`(async()=>{
      for(let i=0;i<100&&!document.getElementById('e');i++)await new Promise(r=>setTimeout(r,15));
      const ahem=new FontFace('Ahem','url(data:font/ttf;base64,${readFileSync(font).toString('base64')})');
      document.fonts.add(await ahem.load());
      await document.fonts.ready;
      const probe=document.createElement('canvas').getContext('2d');
      probe.font='16px Ahem';
      if(probe.measureText('text').width!==64)throw Error('Ahem 글자 너비가 다릅니다.');
      const cells=Array.from(document.querySelectorAll('div'));
      const matches=s=>Array.from(document.querySelectorAll(s),n=>n.id).join('');
      return ['acde','abcde','abcd','','acde'].map(picks=>{
        for(const cell of cells)cell.className=picks.includes(cell.id)?'pick':'';
        return {picks,first:matches('div:nth-child(2 of .pick, #absent)'),
          last:matches('div:nth-last-child(2 of .pick)'),odd:matches('div:nth-child(odd of :where(.pick))'),
          boxes:cells.map(c=>{
            const {x,width,height}=c.getBoundingClientRect();
            return [x,width,height];
          })};
      });
    })()`});
  assert.equal(exceptionDetails,undefined);
  return {product:browserVersion.product,sha256,fontSha256,html,rows:result.value};
}});
console.log(JSON.stringify(captureResult,null,2));
