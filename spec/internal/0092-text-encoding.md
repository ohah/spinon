# 내부 인터페이스 0092 · 문자열과 바이트 변환

**0.1.0-draft** · J05 · [계획](../../plan/j05-encoding.md) · [실행 근거](evidence/j05-encoding-2026-12-27/README.md)

모바일의 지속 세션에 [TextEncoder와 TextDecoder](../../native/v8/src/spinon_encoding_facade.inc)를 설치한다. 웹은 브라우저의 구현을 사용한다.

```js
const bytes = new Uint8Array(4);
const {read, written} = new TextEncoder().encodeInto("한A!", bytes);
const decoder = new TextDecoder("utf-8", {fatal:true});
decoder.decode(bytes.subarray(0, 1), {stream:true}); // ""
decoder.decode(bytes.subarray(1)); // "한A"
```

- 인코더는 UTF-8을 사용한다. 고립 서로게이트는 U+FFFD로 변환한다. 위 결과는 UTF-16 코드 단위 두 개와 출력 네 바이트다. 다음 문자가 들어갈 공간이 없으면 문자 앞에서 멈춘다.
- 디코더는 [encoding_rs 0.8.42](../../crates/spinon-runtime/src/encoding.rs)의 라벨과 별칭을 받아 소문자 표준 이름을 노출한다. 미지원 라벨과 replacement는 RangeError다. 잘못된 바이트는 기본적으로 U+FFFD로 바꾸고 fatal이면 TypeError를 던진다. ignoreBOM을 켜면 첫 BOM도 결과에 남는다.
- stream이 참이면 미완성 바이트를 인스턴스에 보관한다. 마지막 호출이나 변환 오류 뒤에는 새 입력으로 시작한다. 잘못된 입력 타입은 변환 전에 거부한다. [V8 바인딩](../../native/v8/src/spinon_encoding.inc)은 보기를 사용한 경우 지정 범위만 읽고 쓴다. 약한 핸들이 수거되거나 세션이 끝나면 Rust 상태를 해제한다.
- 이 범위에서 공유·가변 버퍼는 TypeError다. 변환 스트림 클래스, 단발 평가 경로, 모든 인코딩의 오류 처리와 전체 Web IDL 호환성은 미판정이다.
