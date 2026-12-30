# 이미지의 표시 크기와 원본 크기

2026-12-31 KST · 0.1.0-draft · [사전 비교](../../../../plan/r01-image-dimensions.md) · [조회 계약](../../0142-layout-read.md#이미지의-자연-크기와-표시-크기) · [적합성 결과](../x16-image-dimensions-2026-12-31/README.md)

## 변경 전과 후

- 기준 커밋 `6777266c5`에서 [같은 입력](../../../../packages/cli/scripts/dom/imagedimensions.js)을 사용했다. 웹에서는 39행이 일치했다. Android에서는 검사 버튼이 나오기도 전에 렌더러가 img.width를 거부했다. 같은 APK를 다시 열어 [오류와 첫 화면](startup/trace.txt)을 대조했다.
- 공통 렌더러에서 이미지의 너비와 높이 속성만 전달하도록 고친 [중간 빌드](before/vite/android-build.json)에서는 앱을 열 수 있었다. 두 번씩 검사했을 때 웹은 통과했고 [Android](before/vite/android-run1.json)와 [iOS](before/vite/ios-run2.json)는 모두 이미지 크기 누락으로 실패했다.
- 변경 후 React 19.2.8로 만든 Vite 8.3.1과 Rspack 2.2.7 앱을 Chrome 159, Android 17 ARM64 AVD, iOS 26.2 Simulator에서 열었다. 여섯 빌드에서 두 번씩 39행을 확인했다. 각 빌드의 초기 화면과 두 실행의 화면·접근성 기록은 [Vite](vite/web-build.json)와 [Rspack](rspack/web-build.json) 디렉터리에 있다. 모바일 설치 파일에서 꺼낸 스크립트와 셸, 실행 파일의 해시를 [빌드별로](payload.json) 남겼다.

## 관찰과 회귀

- 분리된 이미지의 정수 속성과 대입 결과, 잘못된 수신자, 변환 중 예외와 다른 속성 변경, 복제와 읽기 전용 동작을 확인했다. 앱은 같은 요소에서 CSS 선언을 적용하고 너비를 편집한 뒤 해제했다. 원본이 24×16인 동안 내용 크기는 72×48 → 48×25 → 54×25 → 72×48이었다. React로 원본과 클래스를 교체하면 자연 크기 10×10, 바깥 52×36, 내용 40×24가 되고 원본 복원 뒤 처음 값으로 돌아왔다.
- 배율 1과 3의 첫 바깥 크기는 84×60이다. [배율 2.625](vite/chrome-2.625.json)에서 양쪽 2px 테두리는 각각 물리 픽셀 5개로 계산되어 약 83.81×59.81이 된다. 기록 검사에서도 배율별 Chrome 기준을 적용했다.
- 같은 빌드 조합에서 배치 조회 17행, 복제 31행, 그룹 규칙 16행을 두 번씩 확인했다. [아홉 요소 앱](record/matrix.json)의 여섯 빌드에서 초기 상태, 73 입력, 첫 저장, 중복 저장 방지, 초기화까지 30단계를 확인했다.
- 제출한 장면에서 원본을 찾지 못하면 자연 크기가 0이다. 화면에 그려지지 않은 이미지의 디코딩 상태, 네트워크와 주소 해석, 오류 시 대체 표시, 실기기 동작은 여기서 판정하지 않는다.

## 재현

Android 에뮬레이터와 별도 기기 집합의 iOS 시뮬레이터, idb 소켓을 지정한다. 빈 출력 디렉터리 아래에서 다음과 같이 실행한다. 변경 전 조회 실패는 위의 중간 빌드에서 Vite의 imagedimensions 뒤에 `--before-image-dimensions`를 붙여 수집했다.

```sh
for kind in imagedimensions layout clone groupfields
do
  for bundler in vite rspack
  do
    node packages/cli/scripts/check-dom.mjs "$out/$kind-$bundler" "$android" "$ios" "$socket" "$bundler" "$kind"
  done
done
node packages/cli/scripts/check-html.mjs "$out/record" "$android" "$ios" "$socket"
```

저장한 기록만 확인할 때는 저장소 루트에서 실행한다.

```sh
dir=spec/internal/evidence/r01-image-dimensions-2026-12-31
node packages/cli/scripts/dom/verify-image-dimensions.mjs "$dir"
node packages/cli/scripts/verify-dom.mjs "$dir" imagedimensions
node packages/cli/scripts/check-html.mjs "$dir/record" --verify
for kind in layout clone groupfields
do
  node packages/cli/scripts/verify-dom.mjs "$dir/$kind" "$kind"
done
```
