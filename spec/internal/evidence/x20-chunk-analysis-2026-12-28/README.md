# X20 다중 청크 분석 대조

2026-12-28 KST에 [계획](../../../../plan/x20-chunk-analysis.md)과 [분석 규칙](../../../api/analysis.md)을 적용했다. Node 24.20.0, React 19.2.8, Vite 8.3.1, Rspack 2.2.7로 Apple Silicon 개발 호스트에서 실행했다.

```sh
dir=spec/internal/evidence/x20-chunk-analysis-2026-12-28
sh "$dir/run.sh" "$(mktemp -d)/capture"
node --test packages/cli/test/*.test.mjs packages/react/test/*.test.mjs packages/router/test/*.test.mjs
(cd spikes/css-bundler && node --test analyze-local-graph.test.mjs)
```

[재현 입력](run.sh)의 React 앱은 버튼을 누를 때 step.js를 가져온다. 빌드 후 [독립 검사](verify.py)에서 매니페스트의 객체와 maps 디렉터리를 순회했다. 각 파일에 기록된 종류, 바이트 수와 SHA-256을 실제 파일과 비교했다. [결과](results.txt)와 [회귀 검사](tests.txt)를 보관한다.

| 번들러 | JS 파일 개수와 바이트 | 소스맵 개수와 바이트 | 원본 |
| --- | --- | --- | --- |
| Vite | 2개 · 365,027 | 2개 · 633,199 | [Android](vite-android.json) · [iOS](vite-ios.json) |
| Rspack | 3개 · 445,390 | 3개 · 528,977 | [Android](rspack-android.json) · [iOS](rspack-ios.json) |

두 대상에서 각각 같은 개수와 크기를 관찰했다. 실행 그래프에는 분석 자료와 소스맵이 포함되지 않는다. 이 측정은 고정 입력 한 건의 논리 파일 합계이며 번들러 성능 비교, 설치 크기나 실제 기기 실행 결과를 의미하지 않는다. 이전 [모바일 모듈 실행](../x01-cli-graph-2026-12-28/README.md)은 별도의 변경과 입력에서 검증했다.
