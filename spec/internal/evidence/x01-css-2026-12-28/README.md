# X01 · App.css만 변경한 내장 문서

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x01-graph-css.md) · [계약](../../0131-graph-css.md) · [테스트 앱 및 검사기](../../../../packages/cli/scripts/check-embedded.mjs) · [빌드 검사](../../../../packages/cli/test/graph-png.test.mjs)

Node 24.20.0과 React 19.2.8로 두 여백을 각각 새 출력 경로에 빌드했다. Chrome 159는 HTTP로 ESM을 읽었다. Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 시뮬레이터에서는 설치할 바이너리 안에 그래프와 빈 style이 있는지, 원래 CSS 원문이 중복되지 않았는지 확인했다. SPINON_SIM_DEVICE_SET, V8과 전용 idb 소켓을 지정한다.

```sh
for bundler in vite rspack
do
  for padding in 28 44
  do
    node packages/cli/scripts/check-embedded.mjs "$OUT/$bundler-$padding" "$AVD" "$SIMULATOR" "$IDB_SOCKET" "$bundler" "$padding"
  done
done
```

| 번들러와 여백 | Chrome | Android | iOS |
|---|---|---|---|
| Vite 8.3.1 · 28px | [28](vite-28/web-initial.json) | [74](vite-28/android-initial.json) · [그래프](vite-28/android-manifest.json) | [28](vite-28/ios-initial.json) · [그래프](vite-28/ios-manifest.json) |
| Vite · 44px | [44](vite-44/web-tap.json) | [116](vite-44/android-resumed.json) · [그래프](vite-44/android-manifest.json) | [44](vite-44/ios-resumed.json) · [그래프](vite-44/ios-manifest.json) |
| Rspack 2.2.7 · 28px | [28](rspack-28/web-initial.json) | [74](rspack-28/android-initial.json) · [그래프](rspack-28/android-manifest.json) | [28](rspack-28/ios-initial.json) · [그래프](rspack-28/ios-manifest.json) |
| Rspack · 44px | [44](rspack-44/web-tap.json) | [116](rspack-44/android-resumed.json) · [그래프](rspack-44/android-manifest.json) | [44](rspack-44/ios-resumed.json) · [그래프](rspack-44/ios-manifest.json) |

- 각 숫자는 ‘열기’ 왼쪽의 화면 좌표다. Android는 배율 2.625로 환산하면 약 28.19와 44.19 CSS 픽셀이다. 폭 264와 높이 52도 세 환경에서 각각 오차 1 CSS 픽셀 이내였다. 첫 화면과 탭 뒤, 모바일 홈 복귀까지 32개 화면에서 대조했다. 예로 [시작](rspack-44/android-initial.png), [탭](rspack-44/android-tap.png), [복귀](rspack-44/android-resumed.png)를 볼 수 있다.
- 네 모바일 쌍에서 chunks가 동일했다. resources에서 app.css의 objectId만 바뀌었다. JS와 PNG 객체 해시는 같았다. CSS는 각 793바이트다. 번들러별 청크는 Vite 2개, Rspack 3개였다. 첫 탭이 같은 모듈을 두 번 요청한 뒤 ‘초기 0’이 ‘기록 1’로 바뀌고 돌아와도 유지됐다.
- [호스트 검사](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/embedded.rs)는 스타일 생략, UTF-8 오류, 빈 자원, 중복·지연 참조, 타입과 크기 경계를 포함한다. CSS가 다른 자원을 참조하는 문서, 설치형 OTA와 실기기는 포함하지 않았다.
