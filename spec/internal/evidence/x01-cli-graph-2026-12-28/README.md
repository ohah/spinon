# X01·X02·X03 CLI의 React 그래프 확인

2026-12-28 KST에 [계획](../../../../plan/x01-cli-graph.md)과 [CLI 계약](../../../api/cli.md#로컬-모듈-그래프)을 기준으로 실행했다. Apple Silicon, Node 24.20.0, React 19.2.8, Vite 8.3.1, Rspack 2.2.7, Chrome 159, Android API 37 arm64-v8a 에뮬레이터와 iPhone 17 Pro iOS 26.2 시뮬레이터를 사용했다.

[모듈 세션 빌드 절차](../j13-v8-modules-2026-12-28/README.md)로 이번 검증 도구까지 포함한 [실행 파일](runner-sha256.txt)을 만든 뒤 다음과 같이 실행한다.

```sh
export SPINON_GRAPH_BIN="$CARGO_TARGET_DIR/release/spinon-graph"
node --test packages/cli/test/*.test.mjs packages/react/test/*.test.mjs packages/router/test/*.test.mjs
(cd spikes/css-bundler && node --test)
node spikes/js-compat/verify-cli-graph.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL"
```

- [실행 입력](../../../../spikes/js-compat/verify-cli-graph.mjs)은 create 프로젝트의 App.jsx에 상태가 있는 버튼을 두고 클릭할 때만 step.js를 읽는다. 웹은 내부 ESM 컴파일 경로와 React DOM을 사용했다. 모바일은 각각 별도 CLI 프로세스의 graph 출력에 Rust 읽기 도구를 실행한 뒤 [C 진입점](../../0106-v8-modules.md)으로 같은 디렉터리를 열었다. 웹과 모바일은 렌더러와 대상별 빌드가 다르다.
- [실행 원본](results.txt)에서 Vite는 app.js와 동적 청크를 출력했다. Rspack은 공용 0.js를 정적으로 참조하고 동적 청크를 별도로 출력했다. 처음에는 Rspack에서 고정 이름 app.js가 충돌했다. 그래프에서만 진입점에 이름을 부여해 공용 파일과 분리했다.
- 각 번들러에서 Chrome의 실제 버튼 클릭 두 번과 모바일 합성 이벤트 두 번으로 값 0 → 1 → 2를 대조했다. 계산 모듈의 초기화 횟수는 처음에는 미정의이며 클릭 뒤 1, 1이었다. 두 모바일 환경에서 같은 텍스트 노드를 유지했다.
- [회귀 검사](tests.txt)에서 프로젝트 39건과 C02 169건이 통과했다. 공유 파일 저장기를 분리할 때 잘못 지정한 모듈 경로는 기존 결합기 검사에서 발견해 수정했다. [CLI 검사](../../../../packages/cli/test/graph.test.mjs)는 단일 빌드, 맵의 원본, 객체 길이·해시, 기존 출력 보존, 지정자·속성 오류와 재내보내기·순환을 포함한다. J13의 기존 웹과 모바일 검증도 재실행해 원본과 같은 결과를 확인했다.
- OS 터치, GPU 표시, 실기기, APK·앱 내부에서의 그래프 부팅, CSS·이미지 자원과 원격 배포는 이 기록에 포함하지 않는다.
