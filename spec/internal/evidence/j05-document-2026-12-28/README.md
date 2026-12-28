# J05 · 문서 앱의 문자·주소·취소 검사

2026-12-28 · 0.1.0-draft

[계획](../../../../plan/j05-document.md), [JS 기본형](../../../api/js-primitives.md), [Vue 앱](../../../../packages/cli/scripts/primitive-input.vue), [실행기](../../../../packages/cli/scripts/check-primitives.mjs)

Vue 3.5.48 앱을 Vite 8.3.1과 Rspack 2.2.7로 각각 빌드했다. Chrome 159, Android 37.1 ARM64 AVD, iOS 26.2 시뮬레이터에서 초기 화면 → 73 입력 → 검사 → 잘못된 기준 주소 거절 → 다시 검사까지 각 5단계, 총 30개 화면을 저장했다. 빌드마다 파일 해시와 소스맵의 비교 코드를 확인했다. 같은 디렉터리의 각 플랫폼별 build.json에는 원본 입력과 비교 코드 해시, 행 수, 다른 기준을 쓴 행 번호가 있다.

| 두 번째 실행 | Chrome | Android | iOS |
| --- | --- | --- | --- |
| Vite | [웹](vite/web-again.json) | [AVD](vite/android-again.json) | [시뮬레이터](vite/ios-again.json) |
| Rspack | [웹](rspack/web-again.json) | [AVD](rspack/android-again.json) | [시뮬레이터](rspack/ios-again.json) |

두 번 모두 문자 변환 131행, 주소 58행, 취소 26행이 계획과 일치했다. 모바일은 215행 중 210행이 Chrome과 같았다. 공백이 있는 호스트와 빈 쿼리 구분자에 관한 주소 16·36·37·39·40행은 0부터 세며 [Node 24.20.0 기록](../j05-url-2026-12-27/node.json)을 사용했다. 9행은 Chrome을 따른다. 입력값 유지, 버튼 활성화와 결과 문구는 웹 요소와 OS 접근성 트리에서 검사했다. 픽셀 일치나 실기기 지원 판정은 하지 않았다.

전용 가상 장치와 idb 소켓을 준비하고 SPINON_SIM_DEVICE_SET을 지정한 다음 새 출력 경로에서 실행한다.

```sh
node packages/cli/scripts/check-primitives.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-primitives.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
```
