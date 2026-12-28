# X19 · 글자색과 글자 크기의 상속 출처

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x19-inherited.md) · [계약](../../0117-source-locations.md#텍스트-상속) · [예제와 검사기](../../../../packages/cli/scripts/check-rules.mjs)

Node 24.20.0과 React 19.2.8의 개발 서버에서 Chrome 159는 대상 요소를 클릭하고 Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 시뮬레이터는 OS 트리에서 ‘조사 대상’의 중앙을 탭했다. 새 출력 경로와 전용 기기의 SPINON_SIM_DEVICE_SET, idb 소켓, 빌드용 V8을 사용한다.

```sh
node --test packages/cli/test/css-rules.test.mjs
node packages/cli/scripts/check-rules.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite --inherited
node packages/cli/scripts/check-rules.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack --inherited
```

| 번들러 | Chrome | Android | iOS |
|---|---|---|---|
| Vite 8.3.1 | [처음](vite/web-1.json) · [교체](vite/web-2.json) | [처음](vite/android-1.json) · [교체](vite/android-2.json) | [처음](vite/ios-1.json) · [교체](vite/ios-2.json) |
| Rspack 2.2.7 | [처음](rspack/web-1.json) · [교체](rspack/web-2.json) | [처음](rspack/android-1.json) · [교체](rspack/android-2.json) | [처음](rspack/ios-1.json) · [교체](rspack/ios-2.json) |

- [첫 시트](vite/before.css)에서 선택한 문단의 크기 30px은 부모의 3행 25열, 색 #006699는 두 단계 위의 2행 10열에서 왔다. [교체한 시트](vite/after.css)는 부모의 6행에 색 #0088aa, 문단의 7행에 크기 26px을 직접 지정한다. 두 단계 위에 있던 중요 선언은 부모에 새로 지정한 색을 덮지 않았다. 크기는 inherited에서 빠지고 declarations에 남았다.
- 여섯 조합의 첫 선택과 교체 후 선택에서 모두 CLI와 MCP가 일치했다. from과 depth를 같은 revision의 부모·조부모와 대조했다. 이전 revision 조회를 거절했다. [첫 화면](rspack/android-1.png)과 [교체 후](rspack/android-2.png)를 비교할 수 있다.
- [Rust 검사](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect/tests.rs)는 분리된 가지와 형제, [CLI 검사](../../../../packages/cli/test/css-rules.test.mjs)는 누락·색 불일치·비선택·일반 모드에서의 생략을 다룬다. 두 속성 이외의 상속과 실기기는 확인하지 않았다.
