import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {setTimeout as sleep} from 'node:timers/promises';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../../../../tools/css-reference/chromium-session.mjs';
import {cases} from './cases.mjs';

function prepare(limit,value,start,end) {
  const x=document.createElement('input');
  document.body.replaceChildren(x);
  if(limit!==null)x.maxLength=limit;
  x.value=value;
  x.focus();
  x.setSelectionRange(start,end);
  const input=[];
  x.addEventListener('input',e=>input.push([e.inputType,e.data,e.isComposing,x.value]));
  window.snapshot=()=>({value:x.value,start:x.selectionStart,end:x.selectionEnd,input});
}

const [out]=process.argv.slice(2);
assert.ok(out);
const chromiumPath=await findChromiumExecutable();
const browserHash=await sha256File(chromiumPath);
const {captureResult}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
  async function evaluate(expression) {
    const {result,exceptionDetails}=await page.send('Runtime.evaluate',{expression,returnByValue:true});
    assert.equal(exceptionDetails,undefined,exceptionDetails?.exception?.description);
    return result.value;
  }
  const rows={};
  try {
    for(const [key,limit,value,start,end,text,marks] of cases) {
      await evaluate('('+prepare+')(...'+JSON.stringify([limit,value,start,end])+')');
      const initial=await evaluate('snapshot()');
      assert.equal(initial.value,value);
      const composing=[];
      for(const part of marks??[]) {
        await page.send('Input.imeSetComposition',{text:part,selectionStart:part.length,selectionEnd:part.length});
        composing.push(await evaluate('snapshot()'));
      }
      if(text) await page.send('Input.insertText',{text});
      else for(const type of ['rawKeyDown','keyUp']) {
        await page.send('Input.dispatchKeyEvent',{type,key:'Backspace',code:'Backspace',windowsVirtualKeyCode:8});
      }
      rows[key]={initial,composing,result:await evaluate('snapshot()')};
    }
    return {product:browserVersion.product,browserHash,rows};
  } finally {
    try {await page.send('Browser.close');}
    catch(error) {if(error.message!=='Chromium DevTools 연결이 닫혔습니다.')throw error;}
    finally {await sleep(350);}
  }
}});
assert.equal(Object.keys(captureResult.rows).length,cases.length);
writeFileSync(out,JSON.stringify(captureResult,null,2)+'\n',{flag:'wx'});
console.log(captureResult.product,cases.length,'개 길이 제한 관찰');
