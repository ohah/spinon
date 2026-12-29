// 검증용 사본에만 편집기 구동 코드를 추가한다. 제품 빌드에는 이 모듈을 연결하지 않는다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {digest} from '../../src/graph-files.mjs';
import {readOnlyDriver} from '../readonly/driver.mjs';
import {noticeSteps} from '../selection-events/steps.mjs';
import {editorSteps} from '../editor-input/steps.mjs';
import {inputSteps} from '../input-range/steps.mjs';
import {selectionDriver} from '../selection/driver.mjs';

export function fixture(platform,source,selection=false){
  const android=platform==='android';
  assert.ok(android||platform==='ios');
  const template=readFileSync(new URL(android?'editor.java.txt':'editor.mm.txt',import.meta.url),'utf8');
  const driver=selection==='readonly'?readOnlyDriver(platform,template):selection?selectionDriver(platform,template,selection==='notice'?noticeSteps:selection==='event'?editorSteps(platform):selection==='range'?inputSteps:undefined):template;
  const replace=(input,needle,change)=>{
    assert.equal(input.split(needle).length,2);
    return input.replace(needle,()=>change);
  };
  const hook=android?'editor.setHint(c.getString("placeholder"));':'field.placeholder = control[@"placeholder"];';
  const call=android?'inspectComposition(editor,c.getString("value"));':'[self inspectComposition:field value:control[@"value"]];';
  let text=replace(source,hook,hook+'\n'+call);
  if(!android){
    const ivar='NSString *_screenTitle;';
    text=replace(text,ivar,ivar+'\n  UITextField *_testOriginal;\n  NSString *_testValue, *_testStep;');
  }
  const location=android?'    private void keyboardHint(':'- (void)edited:(UITextField *)field {';
  text=replace(text,location,driver+'\n'+location);
  return {text,hashes:{source:digest(source),driver:digest(driver),fixture:digest(text)}};
}
