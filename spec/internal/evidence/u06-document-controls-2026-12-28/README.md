# 문서 앱의 입력과 검색 화면

2026-12-28 한국 시각. [계획](../../../../plan/u06-document-controls.md) · [계약](../../0109-document-controls.md) · [빌드](../../../api/cli.md#react-문서-빌드)

Node 24.20.0, Rust 1.100.0, 웹은 Chrome 400×740과 Vite, Android는 API 37.1 arm64 AVD와 Vite, iOS는 26.2 iPhone 17 Pro Simulator와 Rspack이다. 모바일은 격리한 새 기기에서 앱을 직접 설치했다. 빌드별 파일 크기와 해시는 아래 JSON에서 확인할 수 있다.

| 빌드 | 웹 | Android | iOS |
| --- | --- | --- | --- |
| [편집](../../../../packages/cli/examples/form/App.jsx) | [web](web.json) | [android1](android1.json) | [ios1](ios1.json) |
| [피드](../../../../packages/cli/examples/feed/App.jsx) | [web2](web2.json) | [android2](android2.json) | [ios2](ios2.json) |
| 회전 수정 | 동일 | [android3](android3.json) | 동일 |

## 한 줄 입력과 스크롤

[웹](browser.log)은 agent-browser로 [한글과 이모지](web-input.png)를 채워 출력·Clear·[스크롤](web-scroll.png)·Done을 확인했다. 한글 조합은 모바일에서 검사했다. a는 Android, i는 iOS이며 이미지와 접근성 트리는 별개로 수집했다.

| 입력 | Android Gboard 두벌식 물리 픽셀 | iOS 한국어 두벌식 idb ui text |
| --- | --- | --- |
| ㅎ | [538,1869](a-step-g.png) | [g](i-step-g.png) |
| 하 | [857,1869](a-step-k.png) | [k](i-step-k.png) |
| 한 | [218,1869](a-step-s.png) | [s](i-step-s.png) |
| 한ㄱ | [378,1712](a-step-r.png) | [r](i-step-r.png) |
| 한그 | [861,2026](a-step-m.png) | [m](i-step-m.png) |
| 한글 | [431,1866](a-step-f.png) | [f](i-step-f.png) |
| 한그 | [985,2020](a-step-del.png) | [key 42](i-erase.png) |

모든 단계에서 OS 입력과 GPU 출력이 일치했다. Android는 [완성 트리](a-hangul-tree.xml), iOS는 각 단계의 JSON도 보관했다. 왼쪽 이동 후 삭제하면 [Android의 한그는 그](a-middle.png), [iOS의 Done은 Doe](i-middle.png)가 됐다. Android 피드에서 [전체 선택](a-select.png) 후 [지우기](a-empty-edit.png)와 iOS에서 [연속 삭제](i-empty-edit.png)로 빈 문자열이 전달됐다. [Android 로그](and-ime.log)와 [iOS 로그](ios-ime.log)는 같은 세션의 준비 동작도 포함한다.

Android에서 (841,1900)에서 (841,680)으로, iOS에서 (317,684)에서 (317,182)로 끌면 [Android](a-scroll.png)와 [iOS](i-scroll.png)의 Done 버튼이 나타난다. 탭한 뒤 위로 돌아오면 [Android](a-done.png)와 [iOS](i-done.png) 모두 입력과 출력이 Done이다.

## 피드

[웹 기록](web-feed.log)의 naturalWidth는 192이다. [원본 PNG](../../../../assets/spinon-icon-192.png)와 두 번들러의 데이터 URL을 CLI 테스트에서 바이트 단위로 대조했다. [Android 로그](and-feed.log)와 [iOS 로그](ios-feed.log)에서는 상태 변경 뒤 새 장면 제출을 확인했다.

| 상태 | 웹 | Android | iOS |
| --- | --- | --- | --- |
| 이미지와 제목 세 개 | [화면](web-feed.png) | [화면](android2.png) | [화면](ios2.png) |
| 검색 결과 없음 | [없는제목](web-feed.log) | [ㅎ](a-empty.png) | [ㅎ](i-empty.png) |
| 한글 검색 | [한 건](web-filter.png) | [한 건](a-filter.png) | [한 건](i-filter.png) |
| 상세 | [화면](web-detail.png) | [화면](a-detail.png) | [화면](i-detail.png) |
| 복귀 후 초기화 | [기록](web-feed.log) | [복귀](a-back.png) · [초기화](a-reset.png) | [복귀](i-back.png) · [초기화](i-reset.png) |

[웹 회전 기준](web-rotate.log)은 너비가 바뀌어도 검색어가 유지된다. Android에서 [회전 전](a-before-rotate.png)과 [기존 실패](a-lost.png)를 재현한 뒤 문서 앱의 Activity가 회전 시 크기 갱신을 처리하도록 바꿨다. [수정 후 세로](a-portrait.png) → [가로](a-landscape.png) → [상세](a-landscape-detail.png) → [세로](a-returned.png) → [복귀](a-rotated-back.png) → [초기화](a-rotated-reset.png)를 대조했다. [로그](rotation.log)에서 회전만 할 때 문서 revision 8과 9는 각각 유지됐고 환경 revision은 0 → 1 → 2로 바뀌었다.

이 디렉터리에서 `python3 -I -S compare.py`로 접근성 트리를 재검사한다. 화면 캡처는 직접 대조했다. 빈 입력은 양쪽 트리에서 힌트가 값으로 노출될 수 있어 결과 수와 초기화 버튼의 비활성 상태도 검사한다. 실제 TalkBack·VoiceOver 조작, 실기기와 iOS 회전, 대규모 목록은 여기서 판정하지 않는다.
