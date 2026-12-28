# J18 · 출석 기록에서 실행한 프레임워크와 라이브러리

2026-12-28 11시 31분~35분 KST · 0.1.0-draft · [사전 판정](../../../../plan/j18-frameworks.md) · [전체 모듈 목록과 해시](dependencies.json)

[React 문서 호스트](../../0102-react-document.md), [Vue](../../../api/vue.md)와 [Svelte](../../../api/svelte.md)에서 같은 아홉 HTML 요소로 만든 출석 기록 앱을 실행했다. 프로덕션 조합을 정해 조사한 결과다. 별도 공개 호출 API는 없다. 개발 중 상태 보존이나 공개 호환성 판정을 포함하지 않는다.

| 프레임워크 | Vite 8.3.1 웹 | 모바일 | Rspack 2.2.7 웹 | 모바일 |
| --- | --- | --- | --- | --- |
| React 19.2.8 | 14 / 12 | 16 / 13 | 13 / 14 | 15 / 16 |
| Vue 3.5.48 | 7 / 6 | 8 / 7 | 7 / 9 | 8 / 10 |
| Svelte 5.63.0 | 102 / 45 | 107 / 50 | 109 / 103 | 114 / 108 |

각 칸은 보고된 모듈 수와 전체 소스맵 원본 수다. Android와 iOS의 수가 같았다. 소스맵에만 번들러 런타임이 있거나 최적화로 원문이 사라질 수 있다. 이 수치로 파일별 코드 실행 여부나 성능을 판정하지 않는다.

- React는 웹의 react-dom 19.2.8과 모바일의 react-reconciler 0.33.0을 구분했다. 둘 다 JSX 런타임과 scheduler 0.27.0을 사용했다. [React 여섯 실행](react/matrix.json)에서 두 모바일 대상에 DOM용 런타임이 섞이지 않았다.
- Vue는 compiler-sfc로 변환했다. 두 실행 환경 모두 runtime-core·reactivity·shared를 해석했고 runtime-dom은 웹에만 있었다. 모두 3.5.48이다.
- Svelte 컴파일러는 클라이언트 진입점을 사용했고 모바일에만 스피논 전용 렌더러를 연결했다. Rspack은 전이 의존성 esm-env 1.2.2의 세 파일을 보고했다. 이 세 파일은 소스맵에서 보이지 않았다. Vite의 출력 모듈 목록에는 해당 패키지가 없었다.
- [Vite 여섯 실행](vite/matrix.json)과 [Rspack 여섯 실행](rspack/matrix.json)을 포함해 Chrome 159, Android 37.1 ARM64 AVD, iOS 26.2 ARM64 Simulator에서 총 18개 앱을 확인했다. 처음에는 저장 버튼이 비활성 상태였다. 번호 73을 입력하고 저장한 뒤 두 번째 저장이 차단되고 링크로 초기화되는 다섯 단계의 화면과 DOM 또는 OS 트리를 보존했다. 실기기, 앱 서명 재현성, 다른 라이브러리 조합은 미검증이다.

## 판정과 재실행

[검사기](../../../../packages/cli/scripts/check-dependencies.mjs)는 독립 Node 프로세스로 같은 예제를 다시 컴파일하고 실제 실행 기록의 JS·원본 맵·HTML 또는 셸 54개 해시를 확인한다. 한 프로세스에서 두 컴파일러를 다른 순서로 처음 불러오면 Vue의 조건부 주석 문자열이 달랐다. 이 검사는 CLI와 같은 별도 실행에 한정했다. 기록의 APK·실행 파일 해시는 해당 실행 때 수집했다. 재검사는 모바일 바이너리를 다시 만들지 않는다.

[의존성 대조](../../../../packages/cli/scripts/framework-dependencies.mjs)는 패키지별 manifest, 설치 파일과 매핑된 원문을 대조한다. uses는 같은 결과에 있는 패키지 중 의존성 또는 peer로 선언한 목록이다. filesSha256은 정렬한 패키지 상대 경로, 파일 해시, 맵에 남았는지의 배열을 JSON으로 직렬화해 계산한다. [오류 대조](../../../../packages/cli/test/framework-dependencies.test.mjs)는 전이 모듈 누락·중복·혼입과 원문 교체를 거부한다. 결과 사본으로 조합 누락·중복·플랫폼 변경과 다른 라이브러리 버전도 거부했다.

```sh
bun install --frozen-lockfile --ignore-scripts
node packages/cli/scripts/check-dependencies.mjs --verify spec/internal/evidence/j18-frameworks-2026-12-28
```

새 결과를 수집할 때는 별도 경로와 전용 AVD·Simulator, 해당 Simulator의 idb 소켓을 사용한다.

```sh
mkdir "$OUT"
node packages/cli/scripts/check-html.mjs "$OUT/react" "$SERIAL" "$UDID" "$SOCKET"
for bundler in vite rspack
do
  node packages/cli/scripts/check-frameworks.mjs "$OUT/$bundler" "$SERIAL" "$UDID" "$SOCKET" "$bundler"
done
node packages/cli/scripts/check-dependencies.mjs --record "$OUT"
```
