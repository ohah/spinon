# R12 · J01 실험 재실행

[판정 기준](../../plan/r12-js-compat.md)과 [관측 결과](../../spec/internal/evidence/r12-js-compat-2026-12-27/README.md)를 참고한다. Bun 1.4.2, Node 24.20.0, Apple Silicon macOS에서 이 디렉터리를 기준으로 실행한다. 루트 문서 사이트의 의존성은 사용하지 않는다.

```sh
bun install --frozen-lockfile --ignore-scripts
node --test
node compare.mjs ../../spec/internal/evidence/r12-js-compat-2026-12-27
```

새로 측정할 때는 [고정 V8](../../tools/v8/v8-revision.txt)과 두 플랫폼의 정적 라이브러리, 고정 Android NDK, Xcode, agent-browser와 Chrome이 필요하다. `SPINON_V8_DIR`는 V8 저장소 루트다. 저장소 기본 경로는 `build/v8-source/v8`이다. `IOS_UDID`는 부팅한 iPhone 17 Pro 시뮬레이터, `ANDROID_SERIAL`은 전용 ARM64 에뮬레이터의 식별자로 설정한다.

```sh
set -eu
out="$(mktemp -d)"
bash build-engine.sh "$out"
node probe.mjs node > "$out/node.json"
node probe.mjs web > "$out/web.json"
node probe.mjs ios "$out" "$IOS_UDID" > "$out/ios.json"
node probe.mjs android "$out" "$ANDROID_SERIAL" > "$out/android.json"
node compare.mjs "$out"
```

각 모바일 사례는 새 프로세스에서 같은 Isolate에 두 번 진입한다. 첫 평가에서 초기화하고 두 번째 평가가 JS 값을 직렬화해 `spinon.setText` 콜백으로 보낸다. 실험 CLI는 실제 문서 조작 콜백을 연결하지 않는다. 임시 JS와 AVD에 복사한 파일은 실행 뒤 제거한다. 로컬 출력의 GN 설정과 결과 JSON은 검토를 위해 보존한다. `compare.mjs`는 현재 입력으로 번들을 다시 만들고 원본 네 개의 모듈과 해시, 예상한 성공·실패, 두 모바일의 값을 대조한다.
