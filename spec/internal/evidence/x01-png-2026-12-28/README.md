# X01 · PNG를 분리한 ESM 그래프

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x01-png-urls.md) · [계약](../../0125-graph-png.md) · [같은 앱의 이전 빌드](../x01-embedded-2026-12-28/README.md)

[실행 검사](../../../../packages/cli/scripts/check-embedded.mjs)는 React 19.2.8 앱을 새로 생성하고 icon.png, App.css와 동적 import를 사용한다. 첫 화면의 초기 0에서 열기 버튼을 누르면 기록 1로 바뀐다. 모바일에서 홈을 거쳐 돌아오면 기록 1을 유지했다. 화면 원본과 같은 이름의 JSON에 실제 트리, 모바일의 매니페스트·내장 데이터·바이너리·이미지 해시를 보존했다.

| 환경 | Vite 8.3.1 | Rspack 2.2.7 |
| --- | --- | --- |
| Chrome 159 | [처음](vite/web-initial.png) · [탭](vite/web-tap.json) | [처음](rspack/web-initial.png) · [탭](rspack/web-tap.json) |
| Android 37.1 ARM64 AVD | [그래프](vite/android-manifest.json) · [분석](vite/android-analysis.json) · [복귀](vite/android-resumed.json) | [그래프](rspack/android-manifest.json) · [분석](rspack/android-analysis.json) · [복귀](rspack/android-resumed.json) |
| iPhone 17 Pro iOS 26.2 Simulator | [그래프](vite/ios-manifest.json) · [분석](vite/ios-analysis.json) · [복귀](vite/ios-resumed.json) | [그래프](rspack/ios-manifest.json) · [분석](rspack/ios-analysis.json) · [복귀](rspack/ios-resumed.json) |

- Android와 iOS에서 매니페스트가 참조한 7,283바이트 PNG가 원본과 같았다. JS에서 Base64 본문이 사라졌고, 예약 주소가 있는 청크만 이미지와 연결됐다. Vite 2청크, Rspack 3청크다. 저장한 객체로 다시 구성한 컨테이너와 기대 대상이 실제 바이너리에 들어 있는지도 대조했다.
- [별도 지연 청크 검사](../../../../packages/cli/test/graph-png.test.mjs)에서는 이미지 import를 동적 모듈로 옮겼다. 같은 한글 파일 이름으로 192px와 1024px PNG를 교대로 빌드하면 객체 내용만 바뀌고 JS 해시·청크 참조가 같았다. 외부 파일 링크, 매개변수와 조각을 붙인 요청은 두 번들러에서 모두 거절됐다.
- [픽셀 대조](compare.swift)는 macOS ImageIO로 16쌍을 같은 RGBA8로 읽고 [다른 픽셀 수와 사각형](diff.txt)을 남긴다. 웹은 차이가 없었다. 모바일에서 달라진 부분은 Android y=21~52, iOS y=79~116의 OS 표시줄에 한정됐다. 기종 간 픽셀 일치는 판정하지 않았다.
- [이미지 캐시](../../../../crates/spinon-image/src/snapshot/inline_png/tests.rs)는 미등록·훼손 주소를 거부하고 새 세션의 같은 주소가 과거 픽셀을 읽지 않음을 확인했다. 개발자용 가상 기기에서만 실행했다. 앱 외부 서비스와 실기기 검증은 포함하지 않았다.
- Rspack 설정 파일의 변경으로 과거 J18 입력 해시가 달라진다. 해당 종합 기록 전체 해시가 일치할 때만 [당시 설정](../x16-tools-2026-12-28/55c212034-rspack.mjs.txt)을 대조하고, 현재 설정으로도 독립 빌드 18개의 파일 54개가 같은지 확인했다.

```sh
node --test packages/cli/test/graph-png.test.mjs
node packages/cli/scripts/check-embedded.mjs "$OUT/vite" "$AVD" "$SIM" "$SOCKET" vite
node packages/cli/scripts/check-embedded.mjs "$OUT/rspack" "$AVD" "$SIM" "$SOCKET" rspack
swift spec/internal/evidence/x01-png-2026-12-28/compare.swift spec/internal/evidence
node packages/cli/scripts/check-dependencies.mjs --verify spec/internal/evidence/j18-frameworks-2026-12-28
```

전용 SPINON_SIM_DEVICE_SET과 새 출력 폴더를 사용한다. 소스에 포함된 이전 화면을 대조하려면 전체 근거 디렉터리를 체크아웃한다.
