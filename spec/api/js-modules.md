# JS 모듈과 동적 import

**명세 버전** `0.1.0-draft` · 제안 · 첫 지원 버전 미정 · 별도 패키지 없음

Vite 8.3.1과 Rspack 2.2.7의 고정된 ESM 빌드에서 일반 JavaScript를 확인했다. [React 문서의 내장 그래프](cli.md#문서-앱의-청크-빌드)는 실제 탭으로 지연 실행을 확인했다. 다른 프레임워크의 그래프 통합과 공개 지원 버전은 미정이다. 모바일은 [내부 세션](../internal/0106-v8-modules.md)에 [로컬 그래프](../internal/0103-local-graph.md) 또는 개발자 서명을 확인한 같은 형식의 스냅샷을 전달할 때 적용한다.

## 사용 예

같은 디렉터리에 두 파일을 두고 아래와 같이 실행한다.

```sh
cat > lazy.mjs <<'JS'
export const label = '열기'
JS
cat > main.mjs <<'JS'
import { label } from './lazy.mjs'
export async function check() {
  const [a, b] = await Promise.all([import('./lazy.mjs'), import('./lazy.mjs')])
  console.log(label, a === b, import.meta.url)
}
check()
JS
node main.mjs
```

결과는 `열기 true`와 진입 모듈 주소다. 이 예에서 대상은 정적으로 이미 실행됐다. 첫 클릭까지 평가를 미루려면 정적 참조를 빼고 `a.label`을 사용한다. 모바일에서 재현할 때는 [실행 절차](../internal/evidence/j13-v8-modules-2026-12-28/README.md)의 진입점과 버튼 예제를 쓴다.

## 동작과 차이

| 항목 | 웹 Chrome 159 | Android ARM64 에뮬레이터·iOS ARM64 시뮬레이터 |
| --- | --- | --- |
| `import { name } from './file.js'` | HTTP 모듈을 연결하고 평가 | 출발 청크와 빌드 후 지정자가 정확히 맞는 정적 참조를 연결하고 평가 |
| `import('./file.js')` | Promise가 모듈 네임스페이스로 이행 | 등록된 동적 참조를 마이크로태스크에서 평가해 같은 모듈 네임스페이스를 반환 |
| `import.meta.url` | HTTP 주소 문자열 | `spinon:///chunks/main.mjs` 형태의 식별자 문자열. 청크 ID의 영숫자와 `-`, `_` 외 바이트를 퍼센트 인코딩한다. |
| 수명 | 해당 문서의 모듈 맵 | 세션당 그래프 하나. 같은 대상의 여러 요청은 실행 결과 또는 평가 예외 객체를 공유한다. |

지정자는 문자열이며 생략할 수 없다. 모바일에서는 정적·동적 참조가 같은 출발점과 지정자를 쓰면 대상도 같아야 한다. 순환 참조는 V8 모듈의 초기화 순서를 따른다. Promise의 취소 API는 없다. 동적 요청은 모듈이 실행된 세션의 V8 스레드에서 처리한다. 모듈 로딩 자체가 접근성 트리를 바꾸지 않는다.

그래프에 없는 동적 요청, 다른 모듈에만 허용된 지정자 또는 지원하지 않는 import 속성은 `TypeError`로 거절된다. 일반 스크립트에 `sourceURL`을 붙여도 출처로 인정하지 않는다. 구문·정적 연결 실패와 최상위 await는 모바일에서 진입점 실행 전에 그래프를 거부한다. [문서 앱의 PNG](../internal/0125-graph-png.md)는 같은 스냅샷의 img 주소로 해석한다. 모듈 로더가 임의 파일·네트워크를 탐색하거나 CSS를 가져오지는 않는다.

[구현](../../native/v8/src/spinon_modules.inc)과 [실행 입력](../../spikes/js-compat/module-fixtures.mjs)을 함께 본다. 2026-12-28 초안에 로컬 모듈 실행을 추가했다. 기존 단일 스크립트 호출은 그대로 사용할 수 있다. 이전 공개 모듈 API와 마이그레이션 대상은 없다.

## 서명한 모듈의 수명

[개발용 서명 예제](ota-recovery.md#개발용-서명-예제)에서 모바일 업데이트가 선택한 형식 1의 스냅샷을 세션에 전달한다. 앱·플랫폼·ABI·런타임과 기능 진입점이 맞아야 한다. 서명 검증이나 객체 확인에 실패한 후보는 실행하지 않는다. 게시 폴더가 사라져도 설치된 객체만으로 새 프로세스를 시작한다. 서명된 그래프도 최상위 await와 등록되지 않은 요청에 대한 규칙은 같다.

예를 들어 같은 세션에서 두 번 호출한 `import('./lazy.mjs')`는 하나의 네임스페이스를 공유한다. 새 세션에서 첫 호출은 모듈을 다시 평가한다. 실패한 모듈의 평가 예외도 해당 세션 안에서만 공유한다. 일반 스크립트에 같은 URL을 적어도 등록된 모듈의 출처가 되지 않는다.

[서명과 재시작 비교](../internal/evidence/j13-signed-2026-12-28/README.md)는 전용 Android AVD와 iOS 시뮬레이터에서 수행했다. 웹은 HTTP 모듈을 비교 대상으로 삼는다. 웹에 네이티브 업데이트를 적용하지 않는다. 운영 키, 앱 내 설치 UI와 실기기 검증은 제공 범위 밖이다.
