# 0125 · 그래프의 PNG 주소

**0.1.0-draft** · X01, X20 · [비교 계획](../../plan/x01-png-urls.md) · [실행 근거](evidence/x01-png-2026-12-28/README.md) · [CLI](../api/cli.md#문서-앱의-청크-빌드)

## 경로와 내용

프로덕션 React 문서 앱의 graph --embed에서 두 번들러가 해석한 프로젝트 내부 PNG를 받는다.

```jsx
import icon from './icon.png'
export default function App() {
  return <img alt="스피논" src={icon} />
}
```

[공통 모듈](../../packages/cli/src/graph-png.mjs)은 실제 경로를 프로젝트 기준으로 바꾸고 구분자를 /로 통일한다. UTF-8 경로의 SHA-256 소문자 64자리 앞에 `spinon:///images/`, 뒤에 `.png`를 붙인다. 이 값은 JS 모듈의 기본 내보내기이자 자원 ID다. 앱에는 파일 탐색 권한을 부여하지 않는다. node_modules, 외부로 나가는 경로와 파일이 아닌 입력은 거부한다. 확장자·크기와 PNG 첫 8바이트를 확인한다. 빌드 시 PNG 모듈은 1개당 1 MiB, 총 8 MiB, 최대 1,024개다.

[그래프 추출](../../packages/cli/src/graph.mjs)은 최종 JS의 예약 주소 문자열 리터럴을 찾아 청크별 resourceIds에 중복 없이 기록한다. 등록되지 않은 리터럴은 빌드에서 거부한다. 웹의 JS 인라인 이미지는 그대로다. 계산으로 조립한 주소의 정적 분석과 임의 플러그인에는 적용하지 않는다. [로컬 PNG 배경](0134-style-import.md#로컬-png-배경)은 선언한 스타일에 asset-url로 연결한다. JS와 같은 경로의 PNG를 쓰면 한 주소와 객체를 공유한다. 스타일만 참조할 때는 JS 청크에 이미지 주소를 추가하지 않는다.

자원의 kind는 image, mediaType은 image/png다. objectId는 디스크에 저장하는 원본 PNG의 SHA-256이다. 같은 내용의 다른 주소는 저장 객체 하나를 공유한다. JS와 이미지를 합친 [앱 내부 컨테이너](0124-embedded-graph.md)는 1,024객체와 8 MiB 제한을 적용한다. 이 한도에는 Base64 변환과 JSON 이스케이프가 들어간다. 그래프 버전은 정수 1로 유지한다.

## 세션과 실패

[모듈 제출](../../crates/spinon-runtime/src/session/modules.rs)은 그래프 로더가 검증한 자원 중 예약 주소의 형태·종류·MIME·서명·크기가 어긋나면 인수 오류로 거절한다. V8 평가에 성공한 뒤 문서 변경을 전달하기 전에 해당 세션의 계산 스레드에 원본을 한 번 등록한다. 그래프 안에서 같은 객체를 공유하는 주소는 같은 원본을 가리킨다.

[이미지 캐시](../../crates/spinon-image/src/snapshot/inline_png.rs)는 문서 src의 정확한 주소로 원본을 찾아 기존 PNG 디코더와 픽셀 예산을 적용한다. 주소 누락은 지원하지 않는 원본, 디코드 실패는 잘못된 PNG로 보고한다. 픽셀 캐시가 비워져도 해당 세션의 원본은 유지된다. 네트워크나 파일로 재시도하지 않는다. 신규 세션은 이전 세션의 주소와 픽셀을 사용하지 않는다. PNG 전체의 디코드 가능 여부는 처음 장면이 해당 주소를 사용할 때 판단한다.
