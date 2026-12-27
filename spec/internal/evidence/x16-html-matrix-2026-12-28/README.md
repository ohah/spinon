# SC-HTML-001 · 여섯 프로덕션 빌드의 아홉 요소

2026-12-28 07:17 KST · 0.1.0-draft · [비교 계획](../../../../plan/x16-html-matrix.md) · [요소별 관찰](../../../api/html-observations.md) · [종합 결과](matrix.json)

제품 소스 522900fa0에 [일괄 검사기](../../../../packages/cli/scripts/check-html.mjs)를 추가해 [출석 기록](../../../../packages/cli/examples/record/App.jsx)을 새로 빌드했다. 동일한 예제·CSS·설정·아이콘·입력 검사기와 호스트의 SHA-256을 대조했다. 각 결과에는 앱 산출물과 화면·트리의 해시가 있다. 종합 파일에는 각 결과와 브라우저 접근성 스냅샷의 해시를 기록했다.

| 환경 | Vite 8.3.1 | Rspack 2.2.7 |
| --- | --- | --- |
| Chrome 159, 1280×633, 1배 | [결과](web-vite/result.json) · [저장 트리](web-vite/saved.json) | [결과](web-rspack/result.json) · [저장 트리](web-rspack/saved.json) |
| Android 37.1 ARM64 AVD, 1080×2400, 2.625배 | [결과](android-vite/result.json) · [저장 트리](android-vite/saved.json) | [결과](android-rspack/result.json) · [저장 트리](android-rspack/saved.json) |
| iPhone 17 Pro iOS 26.2 Simulator, 402×874pt, 3배 | [결과](ios-vite/result.json) · [저장 트리](ios-vite/saved.json) | [결과](ios-rspack/result.json) · [저장 트리](ios-rspack/saved.json) |

각 환경에서 처음에는 저장이 비활성이었다. 73을 입력하자 활성화됐고 한 번 저장한 뒤 다시 눌러도 1회와 참가자 한 명을 유지했다. 다시 쓰기를 누르면 값과 목록이 비워졌다. 여섯 조합의 총 30단계를 확인했다. 모바일의 역할과 좌표를 브라우저 DOM과 구분했다. [Android의 OS 텍스트 범위 활성화](../u08-android-link-2026-12-28/README.md)와 [목록 행 번호와 순서 변경](../u08-lists-2026-12-28/README.md)은 별도 검사다.

## 재현

저장소 루트에서 Node 24, CLI 빌드 의존성, agent-browser와 전용 모바일 가상 기기를 준비한다. OUT은 존재하지 않는 새 경로다. SERIAL은 AVD, UDID는 Simulator, SOCKET은 같은 Simulator의 idb 소켓이다. 필요한 경우 SPINON_SIM_DEVICE_SET, AGENT_BROWSER_BIN, IDB를 지정한다. 새 실행에는 앱 설치·입력·제거가 포함된다.

```sh
node packages/cli/scripts/check-html.mjs "$OUT" "$SERIAL" "$UDID" "$SOCKET"
node packages/cli/scripts/check-html.mjs "$OUT" --verify
```

보존한 결과는 당시의 예제와 검사기를 포함한 이 변경에서 아래와 같이 확인한다. 재검사에는 빌드나 기기가 필요하지 않다. 재검사는 저장된 결과의 일관성을 확인하며 새로운 브라우저·OS 동작을 증명하지 않는다.

```sh
d=spec/internal/evidence/x16-html-matrix-2026-12-28
node packages/cli/scripts/check-html.mjs "$d" --verify
python3 -I -S "$d/reject.py"
node --test packages/cli/test/html-matrix.test.mjs
```

[실패 대조](reject.py)에서 조합 누락, 예제 해시 교체, 비활성 값 반전, PNG·트리 교체, 접근성 스냅샷 변경과 종합 항목 삭제를 각각 거부했다. [단위 검사](../../../../packages/cli/test/html-matrix.test.mjs)로 Android 역할 오류와 중복 행, iOS의 잘못된 그룹과 좌표 텍스트도 거부했다.

## 함께 실행한 회귀 검사

[로컬 결과 발췌](tests.txt)는 같은 날 검사한 코드 범위를 구분한다. Rust 두 실행은 공통 패키지가 있어 합산하지 않는다.

- c463ebf13에서 `cargo test --locked --workspace --no-fail-fast --features spinon-runtime/cli-document-inspect,spinon-runtime/cli-document-style`로 2,551개 통과, 실패 0개, 제외 4개였다. 앞선 실행의 긴 문단 시간 초과와 별도 문서 검사 중 라이브러리를 찾지 못한 오류는 이 실행에서 재현되지 않았다. 긴 문단과 17,280개 배치 장면 검사도 통과했다. [문서 갱신 비용과 복구](../r03-document-journal-2026-12-28/README.md)에 성능 비교 조건을 기록했다.
- f75b793ee에서 뒤로 가기용 FFI를 포함해 `cargo test --locked --workspace --exclude spinon-runtime --features spinon-ffi/cli-document-preview --no-fail-fast`로 1,810개 통과, 실패 0개, 제외 2개였다. 이 실행은 런타임 자체의 테스트를 제외했다.
- 일괄 검사기를 포함한 CLI·React·라우터의 Node 검사 101개와 프로덕션 설정의 React 검사 22개가 통과했다.
