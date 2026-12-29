// 고정된 단계만 검증용 앱에 넣는다. 수집기는 다음 단계 이름만 보낸다.
import assert from 'node:assert/strict';
import {steps} from './steps.mjs';

export function selectionDriver(platform,driver,sequence=steps){
  const android=platform==='android';
  const start=android?'if (step.equals("first")) {':'NSString *input = @{';
  const stop=android?'testStep = step;':'_testStep = step;';
  const begin=driver.indexOf(start),end=driver.indexOf(stop);
  assert.ok(begin>=0&&end>begin);
  assert.equal(begin,driver.lastIndexOf(start));
  assert.equal(end,driver.lastIndexOf(stop));
  const commands=sequence.map(({step,range,insert,compose})=>{
    const lines=[];
    assert.match(step,/^[a-z]+$/);
    if(android){
      if(step==='range'){
        lines.push('testInfo = new EditorInfo();','testConnection = field.onCreateInputConnection(testInfo);');
      }
      if(range)lines.push(`field.setSelection(${range[0]},${range[1]<0?'field.length()':range[1]});`);
      if(insert)lines.push(`testConnection.${step==='mark'||compose?'setComposingText':'commitText'}(${JSON.stringify(insert)},1);`);
      if(step==='finish')lines.push('testConnection.finishComposingText();');
      return `if (step.equals("${step}")) { ${lines.join(' ')} }`;
    }
    if(range){
      const position=n=>n<0?'field.endOfDocument':`[field positionFromPosition:field.beginningOfDocument offset:${n}]`;
      lines.push(`field.selectedTextRange = [field textRangeFromPosition:${position(range[0])} toPosition:${position(range[1])}];`);
    }
    if(step==='mark')lines.push(`[field setMarkedText:@${JSON.stringify(insert)} selectedRange:NSMakeRange(${insert.length},0)];`);
    else if(insert)lines.push(`[field insertText:@${JSON.stringify(insert)}];`);
    if(step==='finish')lines.push('[field unmarkText];');
    return `if ([step isEqualToString:@"${step}"]) { ${lines.join(' ')} }`;
  });
  const anchor=android?'.put("caret",field.getSelectionEnd())':'@"caret": @(field.selectedTextRange';
  assert.equal(driver.split(anchor).length,2);
  const prefix=android?'.put("anchor",field.getSelectionStart())':
    '@"anchor": @(field.selectedTextRange ? [field offsetFromPosition:zero toPosition:field.selectedTextRange.start] : -1), ';
  return (driver.slice(0,begin)+commands.join(' else ')+'\n'+driver.slice(end)).replace(anchor,prefix+anchor);
}
