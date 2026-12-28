# J09 · 앱 설정을 저장한 뒤 다시 열기

2026-12-28 KST · 0.1.0-draft · [사전 기준](../../../../plan/j09-settings.md) · [API](../../../api/settings.md) · [내부 경로](../../0127-settings.md) · [앱과 실행기](../../../../packages/cli/scripts/check-settings.mjs)

Vue 3.5.48 문서 앱을 Vite 8.3.1과 Rspack 2.2.7로 빌드했다. Chrome 159는 같은 HTTP 출처에서 새로 열기 버튼으로 페이지를 다시 로드했다. Android 37.1 ARM64 AVD는 am force-stop 뒤 start -W, iPhone 17 Pro iOS 26.2 시뮬레이터는 terminate 뒤 launch로 같은 설치본을 열었다. 각 시나리오를 마치면 테스트 앱을 제거했다. 모바일에서 Vite는 네트워크를 끄고 Rspack은 루프백 출처를 지정해 fetch 유무를 함께 대조했다. 여기서는 HTTP 요청을 보내지 않았다.

```sh
node packages/cli/scripts/check-settings.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-settings.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
```

전용 SPINON_SIM_DEVICE_SET과 idb 소켓, 빈 출력 경로가 필요하다. vite와 rspack 디렉터리에 플랫폼별 화면과 JSON을 같은 이름으로 남겼다. 웹에는 접근성 트리 텍스트도 있다. 적용 버튼을 누르고 예상 문자열을 읽어 다음 7단계가 6가지 조합에서 모두 일치했다.

| 단계 | 표시 | 판정 |
| --- | --- | --- |
| initial | 처음 | 두 사용자의 값이 없다 |
| save | 저장 성공 | 33번째 대기 요청 거절, 순서대로 덮어쓰기, 빈 문자열, 64 KiB 성공과 1바이트 초과 실패 뒤 이전 값 보존 |
| save-restart | 복원 성공 | 한글·이모지와 빈 문자열 복원 |
| clear | 사용자 삭제 | 첫 사용자의 다른 키도 지우고 두 번째 사용자는 유지 |
| clear-restart | 다른 사용자 유지 | 삭제와 보존이 모두 지속 |
| remove | 키 삭제 | 같은 키를 다시 지워도 성공 |
| remove-restart | 처음 | 두 사용자에 조회 값 없음 |

최초 iOS 실행은 [화면](initial-filter.png)에 출석 설정이 보이지만 [관찰값](initial-filter.json)이 비었다. 관찰기가 기본 제목인 출석 기록을 찾고 있었다. 앱의 실제 제목을 전달해 전체 순서를 다시 실행했다. [모바일 파일 테스트](../../../../crates/spinon-runtime/src/session/settings/store/tests.rs)와 [CLI 검사](../../../../packages/cli/test/settings.test.mjs)는 별도다. 실기기, 삭제 후 OS 백업에서의 복원, OTA 데이터 마이그레이션과 전원 차단은 검증하지 않았다.
