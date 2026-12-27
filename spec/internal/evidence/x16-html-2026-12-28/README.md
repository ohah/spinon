# SC-HTML-001 · 첫 릴리스 요소 9개로 출석 기록 작성

**시나리오 버전** `0.1.0-draft` · X16·R01·S08 · 2026-12-28 KST

[비교 계획](../../../../plan/x16-html-flow.md) · [아홉 요소](../../../0003-web-surface.md#첫-공식-릴리스의-html-범위) · [예제](../../../../packages/cli/examples/record/App.jsx) · [검사 명령](../../../../packages/cli/scripts/check-record.mjs) · [OS 입력](../../../../packages/cli/scripts/record-host.mjs)

## 확인한 범위

React 19.2.8, Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7의 document 프로덕션 빌드에서 각각 시작, 번호 73 입력, 저장, 비활성 버튼 재클릭, 링크로 초기화를 실행했다. JS와 소스맵·HTML 크기 및 SHA-256을 빌드 보고서와 대조한 뒤 실행했다. 실기기와 스토어 배포는 포함하지 않았다.

| 환경 | Vite | Rspack | 관찰 |
|---|---|---|---|
| Chrome 159 | [5단계](web-vite/result.json) | [5단계](web-rspack/result.json) | DOM·접근성 트리·마우스 |
| Android 37.1 arm64 AVD | [5단계](android-vite/result.json) | [5단계](android-rspack/result.json) | UIAutomator·adb 입력 |
| iPhone 17 Pro iOS 26.2 Simulator | [5단계](ios-vite/result.json) | [5단계](ios-rspack/result.json) | idb 의미 트리·터치와 문자 입력 |

- 여섯 조합의 저장 횟수는 재클릭 뒤에도 1회였다. 다시 쓰기를 누르면 입력과 목록이 비워졌다. 버튼은 허용 오차 안에서 264×52 CSS 픽셀이다. [웹](web-rspack/saved.png), [Android](android-rspack/saved.png), [iOS](ios-rspack/saved.png)에서 아이콘·문구와 목록 표시도 확인했다.
- 웹은 span과 li의 부모, PNG 원본 너비도 확인한다. 모바일은 OS에 노출하는 이름·상태·편집값과 저장한 항목의 문구를 비교한다. ul·li의 독립적인 모바일 목록 역할, 실제 TalkBack·VoiceOver 발화, 한국어 조합, 외부 탐색은 검증하지 않았다. Android의 링크는 이 빌드에서 Button으로 노출됐다. 링크 의미의 플랫폼 일치 판정은 남아 있다.
- 최초 검사 중 iOS 앱과 이미지의 같은 이름을 잘못 구분하고, 브라우저 열기로 서버 응답을 막는 오류를 발견했다. 역할도 비교하고 페이지 열기는 비동기로 바꿨다. [음성 대조](../../../../packages/cli/test/record.test.mjs)에서 같은 길이로 바꾼 세 파일을 각각 설치·실행 전에 거절했다.
- 각 폴더에서 result.json은 소스·검사기·화면·트리와 번들의 해시, 기기·배율 및 전이 결과다. JSON은 OS에서 읽은 필드를 추린 자료다. 일반 앱의 개인정보를 담지 않도록 이 전용 합성 예제만 사용한다. 전체 빌드 파일은 저장소에 복사하지 않는다.

## 반복 실행

루트에서 새 출력 경로를 지정한다. 웹은 agent-browser, Android는 전용 AVD와 Python 3, iOS는 전용 Simulator 및 해당 기기와 연결된 idb 소켓을 사용한다. 환경 변수 AGENT_BROWSER_BIN과 IDB로 실행 경로를 지정할 수 있다. 빌드와 검사는 동일한 체크아웃과 도구 설정을 사용한다.

```sh
node packages/cli/src/main.mjs build --project packages/cli/examples/record --platform "$PLATFORM" --bundler "$BUNDLER" --out "$BUILD" --json
node packages/cli/scripts/check-record.mjs "$BUILD" "$RESULT" "$DEVICE" "$SOCKET"
python3 -I -S spec/internal/evidence/x16-html-2026-12-28/verify.py
```

PLATFORM은 web, android, ios 중 하나이고 BUNDLER는 vite 또는 rspack이다. 웹에서는 DEVICE와 SOCKET을, Android에서는 SOCKET을 생략한다. 마지막 명령은 보존한 여섯 조합을 재검사한다.
