# J08 · 사용자 시점과 구간의 모바일 비교

2026-12-28 KST · [계획](../../../../plan/j08-user-timing.md) · [계약 0.1.0-draft](../../0120-user-timing.md) · [해시](digests.txt)

[공통 입력](../../../../spikes/js-compat/user-timing.js)의 [Chrome 159 기준](chrome.json)을 [비교 실행기](../../../../spikes/js-compat/verify-timing.mjs)로 Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에 대조했다. 각 플랫폼 34개 관찰을 세 번씩 확인했다. [첫 입력](initial.json)은 개발 측정에 쓰는 객체를 추가하기 전 29개였다.

- [실행 결과](results.txt)는 동명 표시의 시작 시각, 음수 구간, 옵션, 조회·삭제, 원본 객체와 복사본 분리, 순환, 중복 참조와 오류를 포함한다. [세션 검사](../../../../spikes/js-compat/user-timing-checks.inc)는 1,024개 한도와 삭제 후 재사용, 타이머 보류 30ms 후 경과 시간 20ms 이상, 공개 now 교체와 독립적인 시계, 새 세션의 빈 목록을 검사했다. 측정 속도를 비교한 결과는 아니다.
- [Node 검사](../../../../spikes/js-compat/user-timing.test.mjs)는 접근자가 한도 직전에 기록을 추가한 뒤 바깥 호출만 거절되는지도 확인했다. [기존 난수 입력](../../../../spikes/js-compat/crypto.js)의 19개 관찰을 양쪽 모바일에서 세 번씩 다시 비교했다. 실제 난수는 저장하지 않았다.
- [회귀 검사 발췌](regression.txt)는 세 프레임워크의 개발·프로덕션과 두 모바일 실행에서 문서 변경·해제·오류 복구, 두 번들러와 두 전송 방식의 OTA 복구를 포함한다. React는 [보존한 Chrome 문서](../r01-react-document-2026-12-28/chrome.json)를 사용했다. 이번 비교는 V8 지속 세션이며 GPU 화면, 실기기 절전, 전체 브라우저 API는 확인하지 않았다. iOS 실행 파일 링크 때 최소 대상 18.0보다 새 SDK용 객체에 대한 경고가 있었다. 실제 실행은 Simulator 26.2다.

```sh
node --test spikes/js-compat/user-timing.test.mjs
bash spikes/js-compat/build-engine.sh "$BIN" "$CARGO_TARGET_DIR"
node spikes/js-compat/verify-timing.mjs "$BIN" "$AVD_SERIAL" "$SIM_UDID"
```

미리 두 대상의 spinon-ffi release 정적 라이브러리를 빌드하고 SPINON_V8_DIR과 SPINON_SIM_DEVICE_SET을 지정한다.
