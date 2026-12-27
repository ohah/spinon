# X19 · 실행 중인 노드의 JSX·TSX 위치

2026-12-28 KST · [사전 판정](../../../../plan/x19-source-locations.md) · [계약](../../0117-source-locations.md). macOS arm64, Node 24.20.0, React 19.2.8, magic-string 0.30.21. [앱](../../../../packages/cli/examples/components/App.jsx) 원본은 그대로 두고 임시 복사본에서 dev를 실행했다.

| 환경 | Vite 8.3.1 | Rspack 2.2.7 |
| --- | --- | --- |
| Chrome 159 | [응답](web-vite.json) · [화면](web-vite.png) | [응답](web-rspack.json) · [화면](web-rspack.png) |
| Android 37.1 ARM64 AVD | [응답](android-vite.json) · [화면](android-vite.png) | [응답](android-rspack.json) · [화면](android-rspack.png) |
| iOS 26.2 iPhone 17 Pro Simulator | [응답](ios-vite.json) · [화면](ios-vite.png) | [응답](ios-rspack.json) · [화면](ios-rspack.png) |

1. 처음 표시한 뒤, 97531을 입력하고 Add를 누른 뒤, Counter.tsx의 button 앞에 두 빈 줄과 공백 두 칸을 추가하고 Add를 Step으로 바꾼 뒤 조사했다. 텍스트와 입력은 고정한 예제 데이터다.
2. 각 단계의 CLI inspect tree 결과를 표준 입출력 MCP inspect_tree와 비교했다. 같은 revision에서 그 트리의 버튼을 inspect node와 inspect_node로 각각 읽었다. 두 번째와 세 번째 단계에서는 첫 revision으로 노드를 다시 요청했다.
3. [독립 대조](verify.py)가 정규식으로 원본 시작 태그 6곳을 찾아 1부터 센 행과 UTF-16 열을 대조했다. 두 도구의 응답이 일치했고 이전 revision은 STALE이었다. [버튼 위치](results.txt)는 8행 5열에서 10행 7열로 이동했다. 입력값이나 화면 문구는 조사 결과에 포함되지 않았다. 모바일 OS 입력과 GPU 제출된 노드를 대조했으며 실기기는 포함하지 않았다.

[회귀 검사](tests.txt)는 일반 빌드의 표식 제외, 원본 소스맵, 다른 태그와 세대, 숫자 범위와 경로를 포함한다. 저장소 루트에서 재검사한다.

```sh
python3 -I -S spec/internal/evidence/x19-source-2026-12-28/verify.py
node --test packages/cli/test/*.test.mjs packages/react/test/*.test.mjs packages/router/test/*.test.mjs
NODE_ENV=production node --test packages/react/test/*.test.mjs
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked -p spinon-ffi --features cli-document-preview --all-targets -- -D warnings
cargo test --locked -p spinon-ffi --features cli-document-preview --lib
```
