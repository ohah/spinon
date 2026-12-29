import assert from 'node:assert/strict';
import test from 'node:test';
import {parseOtaJson} from '../src/ota-json.mjs';

const parse=text=>parseOtaJson(Buffer.from(text));

test('OTA JSON은 정수를 반올림하기 전의 표기로 검사한다',()=>{
  for(const n of ['0','255','18446744073709551614','18446744073709551615']){
    assert.doesNotThrow(()=>parse('['+n+']'));
  }
  for(const n of ['-0','-5','5.0','50E-1','0e999','18446744073709551616','100000000000000000000']){
    assert.throws(()=>parse('['+n+']'),SyntaxError);
  }
});

test('OTA JSON은 같은 객체 안에서 복원한 키를 비교한다',()=>{
  for(const raw of ['{"":0,"":1}','{"__proto__":0,"__proto__":1}',
    '{"📄":0,"\\ud83d\\udcc4":1}','{"a":[{"a":0}],"\\u0061" \t :1}',
    '{"a":[{"a":0,"a":0}]}','{"a\\\"b":1,"a\\u0022b":2}','{"\\ud800":1}',
    '{"k":"\\udfff"}','{"k":"잘린 문자열\\"}']){
    assert.throws(()=>parse(raw),SyntaxError);
  }
  const value={a:[{a:'\\"},{\\"a\\":1e0'},{a:'📄'}],b:{a:'\\'.repeat(200000)}};
  assert.deepEqual(parse(JSON.stringify(value)),value);
});

test('OTA JSON의 배열과 객체가 공유하는 깊이 한도를 확인한다',()=>{
  const nested=n=>'{"a":['.repeat(n)+'0'+']}'.repeat(n);
  assert.doesNotThrow(()=>parse('['+nested(63)+']'));
  assert.throws(()=>parse(nested(64)),SyntaxError);
});
