// 검증 사본 전용. 일반 앱과 입력 전달 코드를 공유하고 OS 편집기 호출만 추가한다.
import assert from 'node:assert/strict';
import {fixture} from '../composition/fixture.mjs';
import {cases} from './cases.mjs';

export function steps([key,,value,start,end,text,marks],target) {
  assert.ok(start>=0&&end>=start&&end<=value.length);
  const position={
    android:'field.setSelection('+start+','+end+'); testConnection = field.onCreateInputConnection(new EditorInfo());',
    ios:'[field becomeFirstResponder]; field.selectedTextRange = [field textRangeFromPosition:'+
      '[field positionFromPosition:field.beginningOfDocument offset:'+start+'] toPosition:'+
      '[field positionFromPosition:field.beginningOfDocument offset:'+end+']];'
  };
  const result=[];
  function add(step,android,ios){
    assert.match(step,/^[a-z0-9-]+$/);
    result.push({step,android,ios});
  }
  for(const [i,part] of (marks??[]).entries()){
    const quoted=JSON.stringify(part);
    add(key+'-'+i,'testConnection.setComposingText('+quoted+',1);',
      '[field setMarkedText:@'+quoted+' selectedRange:NSMakeRange('+part.length+',0)];');
  }
  const quoted=JSON.stringify(text);
  if(marks&&key!=='commit')add(key,'testConnection.finishComposingText();','[field unmarkText];');
  else add(key,'testConnection.commitText('+quoted+',1);',
    !text?'[field deleteBackward];':key==='middle'?'[field replaceRange:field.selectedTextRange withText:@'+quoted+'];':
      '[field insertText:@'+quoted+'];');
  for(const platform of ['android','ios']) result[0][platform]=position[platform]+' '+result[0][platform];
  // 이미 긴 값에서 표시만 했다가 해제해도 기존 글자가 지워지지 않아야 한다.
  if(target==='android'&&key==='overflow'){
    result.unshift({step:'region',android:position.android+
      ' testConnection.setComposingRegion(1,4); testConnection.finishComposingText();'});
  }
  return result;
}

export function instrument(platform,source){
  const java=platform==='android';
  const {text}=fixture(platform,source);
  const begin=java?'if (step.equals("first")) {':'NSString *input = @{';
  const end=java?'testStep = step;':'_testStep = step;';
  const a=text.indexOf(begin),b=text.indexOf(end);
  assert.ok(a>=0&&b>a&&a===text.lastIndexOf(begin)&&b===text.lastIndexOf(end));
  const code=cases.flatMap(row=>steps(row,platform)).map(row=>{
    const cond=java?'step.equals("'+row.step+'")':'[step isEqualToString:@"'+row.step+'"]';
    return 'if ('+cond+') { '+row[platform]+' }';
  }).join('\nelse ');
  const point=java?'.put("app",testValue)':'@"app": _testValue';
  const data=java?'.put("limit",((DocumentField)field).maxLength).put("status",field.getHint().toString())':
    '@"limit": ((SpinonField *)field).spinonMaxLength ?: @(-1), @"status": field.placeholder, ';
  assert.equal(text.split(point).length,2);
  return (text.slice(0,a)+code+'\n'+text.slice(b)).replace(point,data+point);
}
