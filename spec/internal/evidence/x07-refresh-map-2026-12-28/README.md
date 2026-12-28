# X07 개발 소스맵과 모듈 종류

2026-12-28 · 0.1.0-draft · [사전 비교](../../../../plan/x07-refresh-map.md) · [계약](../../../api/cli.md#문서-앱의-react-fast-refresh) · [검사](../../../../packages/cli/test/refresh-map.test.mjs)

## 원인과 수정

- [첫 검사](before.txt)에서 Vite 8.3.1과 Rspack 2.2.7의 세 플랫폼 모두 저장소 안의 예제와 임시 복사본이 달랐다. 경로에서 상위 디렉터리 이동 부분만 제거하면서 CLI의 파일 경로 일부가 남았다. React 갱신 런타임과 두 공통 모듈만 실제 파일 경로로 식별해 고정 이름으로 기록한다.
- [이름만 고친 검사](fixed-path.txt)에서 Vite 세 대상은 통과했으나 Rspack 세 대상은 JS도 달랐다. 도우미를 앱 폴더의 가상 모듈로 옮겨도 실패했다. Rspack 모듈 식별자를 대조하니 상위 package.json의 type이 module인 예제에서만 label.js가 javascript/esm으로 분류됐다. 모듈 출력 순서와 맵 순서가 함께 달라졌다. 가상 모듈 변경은 제거하고 교체할 수 있는 문법으로 사전에 확인한 .js에 한해 같은 ESM 규칙을 적용했다.
- [재검사](verified.txt)는 Node 24.20.0에서 저장소의 앱과 이름에 공백과 한글을 넣은 외부 복사본을 비교했다. 같은 번들러와 플랫폼에서 JS·맵·문서 해시, 모듈과 중복 개수가 같고, App.jsx와 label.js 및 두 공통 모듈의 원본이 있다. 앱 내부에 같은 이름을 쓰는 경로는 고정 이름으로 바꾸지 않았다. Rspack에서는 복사본의 상위 폴더에 type을 module, commonjs로 지정한 두 경우도 비교했다. 로그에서 로컬 작업 경로 접두사와 줄 끝 공백을 제거했다.

## 실제 갱신

[실행기](../../../../packages/cli/scripts/check-hot.mjs)로 두 번들러의 Chrome 159, Android API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator를 검사했다. 생성한 개발 세션의 첫 상태, 버튼 탭, A→B 수락, CSS 변경, B→C 수락, D 오류의 전체 리로드, D→E 수락 순으로 확인했다. 버튼 값 1과 인스턴스가 두 번의 정상 갱신과 CSS 변경까지 유지되고 D에서 한 번 초기화된다. E에서 새 인스턴스가 유지된다.

| 번들러 | 웹 | Android | iOS |
|---|---|---|---|
| Vite | [기록](vite/web.json) | [기록](vite/android.json) | [기록](vite/ios.json) |
| Rspack | [기록](rspack/web.json) | [기록](rspack/android.json) | [기록](rspack/ios.json) |

단일 문서 개발 앱의 제한된 교체 입력에 대한 검증이다. 모든 앱의 재현 가능한 빌드, 임의 의존성의 소스맵, 실기기 성능은 판정하지 않았다.
