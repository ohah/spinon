# 출석 기록 앱의 Android 링크

2026-12-28 · U08·X16 · [판정 계획](../../../../plan/u08-android-inline-link.md) · [최초 비교](../x16-html-2026-12-28/README.md)

Android 37.1 ARM64 전용 AVD에서 같은 Vite와 Rspack 예제의 프로덕션 APK를 비교했다. [검사 패키지](../../../../packages/cli/scripts/android-link/Inspector.java)는 앱과 다른 프로세스에서 OS의 UiAutomation으로 입력, 저장, 중복 저장 차단과 링크를 통한 초기화를 확인한다.

- [Vite 이전](vite/before.txt)과 [Rspack 이전](rspack/before.txt) 모두 다시 쓰기가 Button이라 실패했다.
- [Vite 수정 후](vite/after.txt)와 [Rspack 수정 후](rspack/after.txt) 모두 저장은 Button이고 다시 쓰기는 TextView였다. 설명이 중복되지 않았고 OS가 보낸 AccessibilityClickableSpan 하나가 5자 전체를 덮었다. 이 범위를 호출하자 기록 없음과 저장 비활성 상태로 돌아왔다.
- 일반 터치도 [Vite](vite/result.json)와 [Rspack](rspack/result.json)의 5단계를 다시 실행했다. 최초 관찰과 대조하면 트리의 역할과 값은 해당 링크에서만 바뀌었다. [화면 비교](pixels.txt)는 1080×2400에서 상하 시스템 영역을 잘라 세로 129부터 2228까지 비교했다. 10쌍 중 9쌍이 같고 Vite 입력 직후에만 편집기 안의 커서 위치에서 5×63 픽셀이 달랐다.

저장소 루트에서 아래 명령으로 보존한 해시와 트리, 픽셀을 검사한다. 픽셀 비교는 macOS에서 실행한다.

```sh
d=spec/internal/evidence/u08-android-link-2026-12-28
python3 -I -S "$d/../x16-html-2026-12-28/verify.py"
python3 -I -S "$d/verify.py"
swift "$d/compare.swift"
```

새 APK는 [최초 비교](../x16-html-2026-12-28/README.md)의 Android 빌드 절차로 만든다. 기존 앱이 설치되지 않은 전용 AVD에서 각 번들러별로 아래 두 검사를 실행한다. `BUILD`는 preview.json과 Spinon.apk를 포함한 디렉터리다. 접근성 검사는 JDK 17 이상, Android SDK 36과 build-tools 36.0.0을 사용한다.

```sh
sh packages/cli/scripts/android-link/check.sh "$SERIAL" "$BUILD" "$OUT/role"
node packages/cli/scripts/check-record.mjs "$BUILD" "$OUT/touch" "$SERIAL"
```

TalkBack의 발화·탐색, 실기기, 임의 링크 이동은 이 결과로 판정하지 않는다.
