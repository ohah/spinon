# J03 · React 전환 중의 입력과 작업 양보

2026-12-28 KST · 0.1.0-draft · [비교 기준](../../../../plan/j03-react-renderer.md) · [스케줄러 계약](../../0090-scheduler-clock.md) · [문서 렌더러](../../0102-react-document.md) · [같은 앱 입력](../../../../packages/cli/scripts/scheduler-input.jsx)

Vite 8.3.1과 Rspack 2.2.7로 React 19.2.8 문서 앱을 만들었다. Chrome 159는 react-dom 19.2.8, Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 시뮬레이터는 react-reconciler 0.33.0을 쓴다. 새 공개 API는 없다. 각 플랫폼의 build.json에는 CLI 산출물의 해시, 모듈 목록, 설치본과 대조한 소스맵 목록이 있다.

- 여섯 빌드 모두 scheduler 0.27.0의 같은 프로덕션 모듈 하나를 쓴다. 원본 SHA-256은 679adff761d31e9426604f80c0e99be44a3e6f4c6834b0218ecf0312a67c171f이다. 고정한 소스와 앱에서 확인한 전역을 대조하면 setImmediate는 모두 없고 Chrome은 MessageChannel과 MessagePort를 가지며 모바일은 두 전역과 Worker 없이 타이머 경로로 진입한다. 내부 포트 호출 횟수를 측정하지 않았다.
- 시작 버튼을 눌러 등록한 작업은 입력 우선 → 일반 → 양보 확인 → 마이크로태스크 → 후속 호출 → 지연 순서였다. 취소한 작업이 실행되거나 순서가 다르면 전환을 시작할 수 없다. useTransition은 별도 완료 버튼이 대기를 풀 때까지 유지한다.
- 대기 중 입력 버튼을 눌러도 전환 상태가 유지되고 입력 횟수가 먼저 증가한다. 완료 버튼을 누르면 전환이 끝나며 입력값과 완료 횟수가 같아진다. 두 번째 반복 뒤 입력 2, 완료 2와 시작만 활성 상태다. 실행한 42단계의 텍스트와 세 버튼 상태가 모두 일치했다. 성능·실기기·미고정 조합의 근거로 쓰지 않는다.

| 두 번째 전환 대기 중 입력 | Vite | Rspack |
| --- | --- | --- |
| Chrome | [DOM](vite/web-2-input.json) | [DOM](rspack/web-2-input.json) |
| Android | [OS 트리](vite/android-2-input.json) | [OS 트리](rspack/android-2-input.json) |
| iOS | [OS 트리](vite/ios-2-input.json) | [OS 트리](rspack/ios-2-input.json) |

[실행](../../../../packages/cli/scripts/check-scheduler.mjs)은 전용 SPINON_SIM_DEVICE_SET과 idb 소켓을 사용한다. [기록 검증](../../../../packages/cli/scripts/verify-scheduler.mjs)의 마지막 두 인자를 생략하면 원래 저장한 트리와 설치된 모듈을 대조한다. 최초 기록 검증기는 경로에 cjs가 없는 중복 파일을 놓쳤다. 파일명으로 대상을 선정한 뒤 전체 경로를 대조하도록 바꿨다. 실제 두 빌드까지 함께 검사했고, 완료 트리를 직전 입력 트리로 바꾼 복사본과 소스맵 목록에 중복 스케줄러를 추가한 복사본은 각각 거절했다.

```sh
node packages/cli/scripts/check-scheduler.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-scheduler.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
node packages/cli/scripts/verify-scheduler.mjs spec/internal/evidence/j03-react-2026-12-28 "$OUT/vite" "$OUT/rspack"
```
