# J15 · 확장 모듈의 등록과 호출

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/j15-native-module.md) · [API](../../../api/native-module.md) · [검사기](../../../../packages/cli/scripts/check-native.mjs) · [입력 앱](../../../../packages/cli/scripts/native-input.jsx)

Node 24.20.0, TypeScript 5.9.3, React 19.2.8, Vite 8.3.1, Rspack 2.2.7을 사용했다. [C++ 구현](../../../../packages/cli/examples/native/notes.cpp)에서 접두어만 다른 이전 바인딩을 만든 뒤 원본으로 복원해 다시 생성했다. [Vite 식별자](vite/bindings.json)와 [Rspack 식별자](rspack/bindings.json)의 두 세대를 각각 비교했다. 두 식별자는 JS와 맵에 있고 C++ 소스는 없어야 한다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-native.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
done
node --test packages/cli/test/native-module.test.mjs packages/platform/test/native.test.mjs
xcrun clang++ -std=c++20 -O2 -Wall -Wextra -Werror -Inative/v8/src -Ipackages/platform/include \
  packages/platform/test/worker.cc -o "$OUT/worker"
"$OUT/worker"
```

|대상|Vite|Rspack|결과|
|---|---|---|---|
|Chrome 159|[웹 대체](vite/web-format.json) · [재호출](vite/web-again.json)|[첫 화면](rspack/web-initial.json) · [거절](rspack/web-reject.json)|전역 함수 없음, UNAVAILABLE 분기, 공통 오류 4건|
|Android 37.1 ARM64 AVD|[결과](vite/android-format.json) · [대기](vite/android-waiting.json)|[거절](rspack/android-reject.json) · [복귀](rspack/android-resume.json)|android 접두어, 오류와 취소 25건, 재개와 재호출|
|iOS 26.2 ARM64 시뮬레이터|[거절](vite/ios-reject.json) · [복귀](vite/ios-resume.json)|[대기](rspack/ios-waiting.json) · [재호출](rspack/ios-again.json)|ios 접두어, 오류와 취소 25건, 재개와 재호출|

웹 4단계와 모바일 각 6단계를 두 번들러에서 확인했다. 각 JSON과 같은 이름의 PNG가 있다. 공통 오류는 미등록 메서드, 잘못된 문자열, 초과 입력, 미리 취소한 신호다. 모바일에서 이전 바인딩, 구현의 실패 반환, 잘못된 UTF-8, 초과 결과, 17번째 요청 거절과 16건 취소가 더해진다. 앱은 한글과 NUL, 이모지와 숫자를 붙인 문자열을 받은 그대로 검사한다. 작업 중 실제 홈으로 나갔다가 앱에 돌아와 결과를 읽고 다시 호출했다.

[작업 스레드 검사](../../../../packages/platform/test/worker.cc)는 실행 중 1건과 대기 15건을 채운 뒤 대기 취소와 추가를 1000회 반복하고 실패, 초과, 65536바이트, 종료 시 작업 회수를 확인한다. 최적화 빌드로 50회 연속 통과했다. Xcode의 AddressSanitizer는 main 진입 전 InitializeShadowMemory에서 진행되지 않아 해당 프로세스를 종료했다. Xcode의 UndefinedBehaviorSanitizer 단독과 Homebrew Clang 23.1.8의 주소·미정의 동작 검사 결합은 통과했다. 이는 Mac에서 스레드 코드만 검사한 결과다.

[CLI 시험](../../../../packages/cli/test/native-module.test.mjs)과 [JS 시험](../../../../packages/platform/test/native.test.mjs)에서 선언·경로·교체·오류·해제와 미리보기 거절을 확인했다. 첫 시험에서 preview-serve가 내는 PROJECT를 USAGE로 예상해 기존 오류 계약에 맞춰 고쳤다. 생성한 타입 선언에서 올바른 호출, 등록 외 이름과 숫자 입력 오류를 strict로 확인했다. 권한 있는 OS 서비스, 실기기와 공개 배포는 제외한다.
