# S08 · Android 접근성 트리의 버튼 교체와 이름 갱신

2026-12-29 · [판정 기준](../../../../plan/s08-android-accessibility-transitions.md) · [갱신 순서](../../0109-document-controls.md#android의-구조와-이름-갱신) · [입력과 결과의 지문](index.json)

Android 17 ARM64 AVD에서 같은 React 앱의 Vite와 Rspack 프로덕션 빌드를 사용했다. 각 번들러 안에서 변경 전후 JS, 소스맵과 셸이 동일하다. 변경 전에는 단계 문구를 갱신한 뒤 이전 버튼을 제거하거나 새 버튼을 추가했다. 변경 뒤에는 일반 뷰의 바뀐 이름을 모아 두었다가 추가·제거를 마치고 문서 순서대로 적용한다.

| 검사 | 각 구현의 관측 수 | 변경 전 불일치 | 변경 뒤 불일치 |
| --- | ---: | ---: | ---: |
| 단계 문구가 바뀐 최초 조회 | 56 | 15 | 0 |
| 250ms 뒤, 500ms 뒤, 캐시 제거 뒤 | 각각 56 | 각각 0 | 각각 0 |
| 별도 진단의 최초 조회 | 28 | 4 | 0 |
| 진단 중 즉시 다시 읽기 | 28 | 1 | 0 |
| 진단 중 캐시 제거 뒤, 250ms 뒤 | 각각 28 | 각각 0 | 각각 0 |

[기존 검사](../../../../packages/cli/scripts/android-link/Inspector.java)는 각 APK를 네 번 설치했다. 1·2회는 구현별로, 3·4회는 두 구현을 번갈아 실행했다. 버튼이 없는 단계와 이름이 비어 있는 버튼 한 개를 구분했다. 숨김·제거 직후 이전 노드의 실행은 거절됐고 활성화는 한 번만 기록됐다. [기존 Vite](before/vite/1-observation.txt)와 [수정 Vite](after/vite/1-observation.txt), [기존 Rspack](before/rspack/2-observation.txt)과 [수정 Rspack](after/rspack/2-observation.txt)을 비교할 수 있다.

[진단 앱](../../../../packages/cli/scripts/button-name/transitions/Inspector.java)은 같은 APK마다 두 번 실행했다. 각 행의 네 표본은 조회 시작과 끝의 경과 밀리초, 단계와 버튼 이름이다. null은 버튼이 없음을 뜻한다. 뒤 배열은 대상 앱의 내용 변경 이벤트를 받은 시각과 유형이다. 버튼을 숨기거나 추가·교체한 다섯 단계에서 첫 이벤트는 [수정 전](before/vite/probe-1-observation.txt) 이름 변경(4), [수정 뒤](after/vite/probe-1-observation.txt) 하위 트리 변경(1)이었다. 유형의 의미는 [Android 접근성 이벤트 명세](https://developer.android.com/reference/android/view/accessibility/AccessibilityEvent#CONTENT_CHANGE_TYPE_SUBTREE)를 따른다. 캐시 제거 전에 정상화된 경우도 있어 캐시만으로 원인을 설명할 수 없다.

두 번들러에서 번호 입력·저장·목록의 행과 열·링크 초기화, 상세 제목 변경과 목록 복귀, 연속 탭의 실제 대상과 표면 제출도 검사했다. 화면 제목 예제에 있는 웹 분기의 window 진단은 두 빌드에 모두 남겼다. 시뮬레이터 비교, 실제 보조 기술의 발화와 실기기 전체의 일관성은 이 검사에 포함하지 않았다.

```sh
node packages/cli/scripts/button-name/transitions/verify.mjs spec/internal/evidence/s08-android-accessibility-transitions-2026-12-29
```

새 진단에는 전용 AVD의 시리얼, Android 빌드 폴더, 새 출력 경로 순으로 [검사 스크립트](../../../../packages/cli/scripts/button-name/transitions/check.sh)에 전달한다. 최초 값을 재시도로 덮어쓰지 않는다.
