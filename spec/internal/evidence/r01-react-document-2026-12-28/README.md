# R01·S05 문서 대조 기록

2026-12-28 KST에 Node 24.20.0, Bun 1.4.2, Vite 8.3.1, React 19.2.8, react-reconciler 0.33.0으로 실행했다. [사전 기준](../../../../plan/r01-react-document.md)과 [계약](../../0102-react-document.md)을 적용했다.

1. 루트에서 `bun install --offline --frozen-lockfile --ignore-scripts` 후 `node --test packages/react/test/*.test.mjs`를 기본 환경과 `NODE_ENV=production`에서 각각 실행했다. 두 번 모두 14건 통과했다. CLI·router와 합친 기본 실행은 32건 통과했다.
2. `node packages/react/fixture/build.mjs "$OUT/web"`으로 두 모드의 웹·모바일 스크립트를 만들었다. 루프백 HTTP로 두 index.html을 Chrome 159에서 열고 agent-browser 0.31.1로 `globalThis.trace`를 읽었다. 두 모드의 [결과](chrome.json)는 바이트가 같았다. 태그·속성·텍스트와 순서를 비교하고 동일한 키 c의 노드 동일성은 각 런타임에서 직접 검사했다. 이미지는 로컬 주소 문자열만 관찰했다.
3. `cargo build --locked -p spinon-ffi --release --target aarch64-apple-ios-sim --target aarch64-linux-android` 후 `bash spikes/js-compat/build-engine.sh "$OUT/bin" "$CARGO_TARGET_DIR"`을 실행했다. 모드마다 모바일 코드 앞에 `globalThis.expected = `와 Chrome JSON, 세미콜론과 줄바꿈을 붙였다.
4. Android API 37 arm64-v8a 에뮬레이터의 adb shell과 iPhone 17 Pro iOS 26.2 시뮬레이터의 simctl spawn으로 각각 `android-session --document 입력.js`와 `ios-session --document 입력.js`를 실행했다. [네 결과](results.txt)와 [입력·실행 파일 해시](digests.txt)를 남겼다. 노드 2에 전달한 이벤트는 교체한 함수만 호출했고 분리 뒤에는 무시됐다. 마지막에 1,048,577자와 속성 변경을 한 묶음으로 보내 거부 후 기존 요소·속성·본문 보존을 확인했다.

브라우저와 속성 순서가 결과에 영향을 주지 않도록 비교 항목을 이름순으로 읽었다. 비교한 대상은 논리 문서와 노드 이벤트다. 하드웨어 입력, 화면 픽셀, IME, 이미지 로딩, 접근성, 실기기는 이 결과에 포함하지 않는다.
