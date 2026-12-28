# SC-UI-001 · 혼합 자식과 동기 조회

2026-12-28 · 0.1.0-draft · S08, X16, J10 · [0002](../../../0002-ui-tree-events.md) · [0007](../../../0007-dom-compatibility.md) · [0009](../../../0009-conformance-scenarios.md) · [사전 기준](../../../../plan/s08-ui.md)

## 빈 문서

[동일 입력](../../../../packages/cli/scripts/dom/mixed.js)을 빈 문서에서 두 번씩 실행했다. 웹은 HTML 문서를 만든 뒤 초기 노드를 모두 제거했다. 두 모바일은 렌더러를 등록하기 전 새 V8 세션을 사용했다. UI 렌더링이나 화면 배율·색상에 따른 값은 이 단계에 없다. [검사기](../../../../packages/cli/scripts/check-mixed.mjs)는 모든 변경을 같은 JS 실행 흐름에서 검사한다.

| 환경 | 원본 실행 | 결과 |
| --- | --- | --- |
| HeadlessChrome 159 | [첫 문서](empty/chrome-1.json) · [새 문서](empty/chrome-2.json) | 11행 동일, 통과 |
| Android 17 API 37 ARM64 AVD | [세션과 입력 해시](empty/android.json) · [1회](empty/android-1.log) · [2회](empty/android-2.log) | 11행과 변경 번호 12쌍 일치, 통과 |
| iPhone 17 Pro iOS 26.2 Simulator | [세션과 입력 해시](empty/ios.json) · [1회](empty/ios-1.log) · [2회](empty/ios-2.log) | 11행과 변경 번호 12쌍 일치, 통과 |

각 단계에서 노드의 종류·이름·자식 순서·문자열을 직렬화하며 부모와 형제의 동일성 및 처음 얻은 자식 목록의 갱신을 검사한다. 두 삽입 시도는 HierarchyRequestError다. [트리 SHA-256](empty/result.json)에서 end, self, descendant, restore가 같고 remove가 다르다. Chrome이 연결된 트리에서 센 변경 건수는 두 거부 전후 7이고 삭제와 복원 뒤 9다. 모바일에서는 문서와 렌더 트리 번호가 각각 15·7을 유지한 뒤 16·8과 17·9로 바뀌었다. 모바일 문서 번호에는 연결 전 일곱 노드 생성과 id 대입도 들어간다.

모바일은 [실행한 코드](empty/case.js) 안에서 Chrome의 직렬화 결과와 미리 정한 변경 번호를 대조한다. 값이 하나라도 다르면 세션이 오류를 반환한다. 로그의 browser_apis=matched는 이 비교가 통과했다는 [실행기](../../../../spikes/js-compat/session.cc)의 출력이다. JSON에 보관한 모바일 번호는 기기 안에서 대조한 기대값이며 별도 추출한 런타임 덤프는 없다.

## 앱에서 반복한 입력

Node 24.20.0과 React 19.2.8로 같은 함수를 넣은 프로덕션 앱을 만들었다. 렌더러 소유 문서 안에서 분리한 루트를 검사한다. 버튼을 두 번 누르고 각 실행에서 11행과 다음 작업에서의 참조 보존을 확인했다. 6개 앱 모두 통과했다. 아래 파일에 화면 배율·뷰포트·언어·색상 설정과 번들·지도·HTML 해시를 보관했다. 초기와 두 입력 후의 화면과 트리는 같은 폴더에 있다.

- Vite 8.3.1의 [웹](vite/web-build.json) · [Android](vite/android-build.json) · [iOS](vite/ios-build.json)
- Rspack 2.2.7의 [웹](rspack/web-build.json) · [Android](rspack/android-build.json) · [iOS](rspack/ios-build.json)

## 재현

전용 가상 기기와 SPINON_SIM_DEVICE_SET, idb_companion, agent-browser가 필요하다. CARGO_TARGET_DIR 아래 두 ARM64 타깃의 release spinon-ffi 라이브러리로 세션 실행기를 만든다.

```sh
bash spikes/js-compat/build-engine.sh "$BIN" "$CARGO_TARGET_DIR"
node packages/cli/scripts/check-mixed.mjs "$OUT/empty" "$BIN" "$AVD" "$UDID"
for bundler in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" mixed
done
node packages/cli/scripts/check-mixed.mjs "$OUT/empty" --verify
node packages/cli/scripts/verify-dom.mjs "$OUT" mixed
```

저장본은 OUT을 spec/internal/evidence/s08-ui-2026-12-28로 두고 마지막 두 명령으로 재검사한다. 원본과 비교 코드·기대값, 트리 해시, 세션 통과 기록, 앱 입력 해시와 단계별 화면 헤더·접근성 상태를 확인한다. 저장본 검사만으로 네이티브 실행이나 픽셀을 다시 측정하지 않는다. HTML 파서와 em의 표시, 실기기와 보조 기술은 범위 밖이다.
