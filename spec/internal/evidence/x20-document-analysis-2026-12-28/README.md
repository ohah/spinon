# X20 · 문서 앱의 내장 CSS와 이미지

2026-12-28, macOS Apple Silicon, Node 24.20.0, Vite 8.3.1, Rspack 2.2.7. [비교 계획](../../../../plan/x20-document-analysis.md)과 [분석 형식](../../../api/analysis.md#문서-앱에-포함된-자원)을 사용했다.

```sh
dir=spec/internal/evidence/x20-document-analysis-2026-12-28
sh "$dir/run.sh" "$(mktemp -d)/capture"
node --test packages/cli/test/*.test.mjs packages/react/test/*.test.mjs packages/router/test/*.test.mjs
(cd spikes/css-bundler && node --test analyze-local-graph.test.mjs)
```

[실행기](run.sh)가 [피드 예제](../../../../packages/cli/examples/feed/App.jsx)를 빌드했다. [독립 검사](verify.py)는 원본 PNG를 직접 인코딩하고 CSS를 원본 파일에서 읽어 HTML·JS의 해당 바이트 위치와 SHA-256을 대조했다. [실행 결과](results.txt)에서 여섯 조합 모두 CSS가 1,052바이트였고 원본 PNG 7,283바이트의 data URL이 JS에서 9,734바이트를 차지했다.

| 번들러 | 웹 | Android | iOS |
| --- | ---: | ---: | ---: |
| Vite | [2,538,746](vite-web.json) | [1,831,195](vite-android.json) | [1,831,195](vite-ios.json) |
| Rspack | [2,544,698](rspack-web.json) | [1,847,121](rspack-android.json) | [1,847,121](rspack-ios.json) |

표는 소스맵을 포함한 출력 합계다. 내장 자원 크기를 한 번 더 합산하지 않았다. [회귀 검사](tests.txt)에는 중복 이미지와 주석, 한글과 이모지 앞뒤의 바이트 위치, 잘못된 base64, 기존 앱과 그래프 분석이 포함된다. 실제 앱 설치와 네트워크 전송량은 측정하지 않았다.
