# C11.4 Blink GridSet 원인 조사 · 기준선 재생성 pass01

## 범위

이 실행은 병합된 four-fit fixture와 현재 pinned Chrome oracle에서 기준 장면을 다시 만들고, main에 추적된 RuntimeSession 표본으로 1 LayoutUnit 차이를 재현하는 단계다. Blink source checkout·수정·빌드와 sizing-stage 계측은 시작하지 않았다. 전체 CSS Grid/WPT 또는 C11.4 완료 근거가 아니다.

## 고정 입력과 도구

- 기준 fixture: `tests/fixtures/css/c11/root-html-grid-repeated-text-row-span-four-fit-mixed-auto-minimum-precomparison.html`, SHA-256 `66593c91c6861a227afec578f4d9b3cde2d27d87e396462c6ca63a7b374f0e6b`.
- Chrome for Testing: macOS arm64 `157.0.8103.79`. 공식 archive는 [Google 저장소](https://storage.googleapis.com/chrome-for-testing-public/157.0.8103.79/mac-arm64/chrome-mac-arm64.zip)에서 확인했고 크기는 196,632,905 bytes, MD5는 `aeb0d2b8944607383ef097d9c39070bc`다. 실행 binary SHA-256은 `daea712798310e5618a067d1d0de7cb22ec2e4a20e5cbbd8ce0a31b3dc89c96a`.
- Agent Browser `0.31.1`, macOS `26.5.1`, arm64, Node `v24.19.0`, DPR 1, viewport `1280×900 CSS px`.
- Chromium source instrumentation 대상 revision `6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f`는 계획에 고정되어 있다. 이번 실행은 그 source checkout/build를 하지 않았다.
- [전체 capture manifest](./capture-manifest.json), [독립 verifier 결과](./verification.json), [capture script](./capture-chrome.mjs)와 [verifier](./verify-chrome-matrix.py)를 보존한다.

## Chrome 기준 장면

고정 fixture를 Chrome에서 다시 실행해 138,240 scenes와 720 track lists를 수집했다. 독립 검증은 15개 fit-position 집합, 24 cap 순서, 두 tail 순서, 네 topology, 모든 mask 및 11,520 uniform endpoint controls를 검사해 통과했다. 전체 scene-record stream은 이전 main-owned 138,240개 scene stream과 138,240/138,240 byte-identical했다. 압축 artifact hash는 capture metadata가 달라 서로 다르다.

새 3,840-scene RuntimeSession 입력 표본은 현재 capture에서 결정 규칙으로 재생성했고 독립 sample verifier가 통과했다. 이전 main-owned sample과 새 sample의 scene record는 3,840/3,840 byte-identical하다. 이 파일은 Chrome 기대값 입력이며 RuntimeSession 출력 로그가 아니다. [신규 sample](./runtime-matrix-3840.ndjson.gz), [표본 verifier](./verify-runtime-sample.py).

## RuntimeSession 비교

고정 source의 mixed-minimum matrix는 3,840 sample에서 3,820개가 Chrome 기대값에 맞고 20개 item-frame component가 정확히 1 LayoutUnit(1/64 CSS px, 0.015625px) 차이 났다. 첫 일반 matrix 실행은 sample index 2948 / Chrome scene index 103556에서 `C` item height의 +1 LU 차이를 보고하고 중단됐다. 임시 진단 실행은 예외를 scene마다 수집해 mismatch 20개 전체를 확인했다. 이때 `matrix.rs`는 실행 전후 SHA-256 `5144312c8b703748d3a5181f0b022cb911d112b6313f1c27e9e5dc27ceeaf35c`로 복구되었다. 임시 diagnostic source는 저장소에 남기지 않았다.

[mismatch 후보 JSON](./runtime-candidate-diff-pass01.json)은 20개 scene ID, input shape, Chrome row/frame, 관측 차이를 담는다. +1 LU 14건, −1 LU 6건이다. 이 결과는 3,840 sample에 한정되며 전체 138,240 RuntimeSession 행렬은 실행하지 않았다. 차이가 발생한 Blink sizing 단계나 Spinon 내부 원인은 아직 특정하지 않았다.

진단 실행의 raw stdout은 파일로 보존하지 않았고, 일회성 collector 코드도 저장소에 남기지 않았다. 따라서 3,820개 match와 20개 actual 값은 그 실행에서 기록된 후보 JSON으로만 확인할 수 있으며, 보존된 파일만으로 RuntimeSession 비교를 다시 실행하거나 전체 3,840개 결과를 독립 재현할 수 없다. [후보 검증기](./verify-runtime-candidates.py)는 oracle 기대값, scene 대응, 입력 hash와 후보 산술만 검증하며 RuntimeSession actual 값 자체를 재현하지 않는다. [검증 결과](./runtime-candidate-verification-pass01.json)에도 이 경계를 기록했다. 이 제한을 해소하기 전에는 20개를 재현 가능한 런타임 불일치 확정치로 확대하지 않는다.

같은 current source의 uniform endpoint 양성 대조 11,520 scenes는 pass했다(1 test, 776.31초). 이 시간은 benchmark 결과가 아니다. 새 Chrome full scene stream이 이전 main-owned oracle과 동일함을 먼저 확인한 뒤 기존 tracked sample을 사용하는 test를 실행했다.

## 다음 gate와 한계

다음 단계는 같은 macOS arm64·GN args·Content Shell target의 Chromium source/DEPS 크기, peak intermediate/output, 보존 artifacts와 reserve를 재현 가능한 byte 근거로 계산하는 것이다. 이 예산이 승인 기준을 넘거나 계산 근거가 불완전하면 source fetch·GN generation·build는 시작하지 않는다. 현재 resource gate는 계속 닫혀 있다.

이번 작업은 Chromium source instrumentation, 전체 RuntimeSession scene matrix, Android/iOS, GPU surface pixel, WPT runner, hardware GPU, 실기기를 검증하지 않았다. 공식 C11.4/C11 체크는 미완료, 공식 완료 수는 `78/214`, 내부 계약 숫자 버전은 `0.1.0`으로 유지한다.

증거의 대응 관계와 재현 한계를 별도로 검토한 [실행 증거 적대적 검토 20개](./runtime-evidence-review-pass01-20.md)를 함께 보존한다.

## 문서 미리보기 빌드

저장소 전체 `mise exec -- bun run docs:build`는 이번 경로 밖의 기존 evidence 문서들에서 dead link 검증 오류가 발생해 실패했다. 변경 문서와 관련 기준 문서만 선택한 root 39개 파일은 RSPress `2.0.22`로 빌드됐고 20개 Markdown HTML route를 만들었다. hand-authored `spec/public/roadmap.html`은 RSPress 변환 대상이 아니어서 결과 사이트 root에 원본 HTML로 별도 복사했다. 선택 빌드와 출력 hash는 [selected build 기록](./selected-doc-build-pass01.json)에 둔다. 이 결과는 전체 문서 사이트 빌드 통과를 뜻하지 않는다.
