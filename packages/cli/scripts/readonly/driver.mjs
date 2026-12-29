// 전용 검증 사본에서만 입력기를 구동한다. 일반 빌드는 이 단계를 알지 못한다.
import assert from 'node:assert/strict';

export const steps=['range','attempt','value','open','mark','lock','late','off','remove','fresh'];
export const nextPhase=new Map([['value',1],['open',2],['lock',3],['off',4],['remove',5]]);

const android=`if (step.equals("range")) {
    field.setSelection(1,3);
} else if (step.equals("attempt")) {
    Bundle args = new Bundle();
    args.putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, "시도");
    if (field.performAccessibilityAction(AccessibilityNodeInfo.ACTION_SET_TEXT, args)) throw new AssertionError();
} else if (step.equals("mark") || step.equals("fresh")) {
    field.setSelection(field.length());
    testConnection = field.onCreateInputConnection(new EditorInfo());
    if (step.equals("mark")) testConnection.setComposingText("한",1);
    else testConnection.commitText("!",1);
} else if (step.equals("late")) {
    testConnection.commitText("끝",1);
}
`;

const ios=`if ([step isEqualToString:@"range"]) {
    UITextPosition *a = [field positionFromPosition:field.beginningOfDocument offset:1];
    UITextPosition *b = [field positionFromPosition:field.beginningOfDocument offset:3];
    field.selectedTextRange = [field textRangeFromPosition:a toPosition:b];
} else if ([step isEqualToString:@"attempt"]) {
    [field insertText:@"시도"];
    [field deleteBackward];
    [field replaceRange:field.selectedTextRange withText:@"변경"];
    [field setMarkedText:@"ㅎ" selectedRange:NSMakeRange(1,0)];
} else if ([step isEqualToString:@"mark"] || [step isEqualToString:@"fresh"]) {
    [field becomeFirstResponder];
    field.selectedTextRange = [field textRangeFromPosition:field.endOfDocument toPosition:field.endOfDocument];
    if ([step isEqualToString:@"mark"]) [field setMarkedText:@"한" selectedRange:NSMakeRange(1,0)];
    else [field insertText:@"!"];
} else if ([step isEqualToString:@"late"]) {
    [field setMarkedText:@"끝" selectedRange:NSMakeRange(1,0)];
    [field insertText:@"끝"];
}
`;

export function readOnlyDriver(platform,template) {
  const java=platform==='android';
  const start=java?'if (step.equals("first")) {':'NSString *input = @{';
  const stop=java?'testStep = step;':'_testStep = step;';
  const begin=template.indexOf(start),end=template.indexOf(stop);
  assert.ok(begin>=0&&end>begin);
  assert.equal(begin,template.lastIndexOf(start));
  assert.equal(end,template.lastIndexOf(stop));
  const caret=java?'.put("caret",field.getSelectionEnd())':'@"caret": @(field.selectedTextRange';
  assert.equal(template.split(caret).length,2);
  const details=java?
    '.put("anchor",field.getSelectionStart()).put("selectable",field.isTextSelectable()).put("editable",field.onCheckIsTextEditor())':
    '@"anchor": @(field.selectedTextRange ? [field offsetFromPosition:zero toPosition:field.selectedTextRange.start] : -1), '+
    '@"copy": @([field canPerformAction:@selector(copy:) withSender:nil]), @"cut": @([field canPerformAction:@selector(cut:) withSender:nil]), ';
  return (template.slice(0,begin)+(java?android:ios)+template.slice(end)).replace(caret,details+caret);
}
