# D01 · 플랫폼 WebView에 로컬 안내문 삽입

2026-12-29 · [0.1.0-draft 계약](../../0155-local-web-view.md) · [판정 기준](../../../../plan/d01-local-web.md) · [실행 입력](../../../../packages/cli/examples/local-page/App.jsx) · [화면 표본 결과](summary.json)

macOS ARM64, Node 24.20.0, React 19.2.8의 문서 앱을 Vite 8.3.1과 Rspack 2.2.7 프로덕션 모드로 빌드했다. 웹은 HeadlessChrome 159, Android는 17 API 37.1 ARM64 AVD, iOS는 iPhone 17 Pro iOS 26.2 Simulator다. V8 7b50b62cb18f28617959e8452e2cd18195b38bcf의 모바일 GPU 경로에서 로컬 안내문에만 시스템 웹 뷰를 배치했다.

| 번들러 | 웹 | Android | iOS |
| --- | --- | --- | --- |
| Vite | [관찰](vite/web/run.json) · [수정](vite/web/change.png) | [관찰](vite/android/run.json) · [복귀](vite/android/resume.png) | [관찰](vite/ios/run.json) · [복귀](vite/ios/resume.png) |
| Rspack | [관찰](rspack/web/run.json) · [수정](rspack/web/change.png) | [관찰](rspack/android/run.json) · [제거](rspack/android/remove.png) | [관찰](rspack/ios/run.json) · [복원](rspack/ios/restore.png) |

- 초기 표시, 제목과 본문 변경, 제거, 복원과 두 모바일의 홈 복귀를 합해 여섯 앱에서 28단계, 버튼 입력 18번을 확인했다. 꺾쇠와 앰퍼샌드를 포함한 본문이 문자로 전달됐다. 화면에서 배경 여섯 지점과 두 글줄의 잉크를 검사했다. 제목·본문 영역의 글자 모양이 변경 후에는 다르고 복귀·복원 후 각각 직전 내용·최초 내용과 같았다. 위치·크기의 최대 오차는 Android 0.191 논리 단위 이내, 웹과 iOS 0이었다.
- [첫 Android 실행](initial/crash/run.json)은 4953번 프로세스에서 화면을 전환하고 홈으로 갔을 때 [창 표시 변경 중 예외](initial/crash/crash.txt)가 발생했다. [재시작 화면](initial/crash/resume.png)은 5197번 프로세스에서 초기 값으로 돌아갔다. 표면 소멸 콜백 중에 형제 뷰를 없애지 않도록 다음 주 스레드 작업에서 부착 상태를 확인하고 제거하게 했다.
- [중간 실행](initial/duplicates/run.json)은 복귀 뒤 같은 프로세스와 내용을 유지했지만 외부 이름 외에 WebView의 제목과 본문도 각각 노출됐다. 중요도 설정만으로는 전체 트리 조회에서 중복됐다. 바깥 뷰에서 접근성 자식 열거와 내부 이벤트 전달을 막았다. 최종 두 번들러에서 각 한 항목이 남았다. [Vite](repeat/vite/android/run.json)와 [Rspack](repeat/rspack/android/run.json) 모두 같은 APK를 새 프로세스로 재실행해 다섯 단계씩 다시 확인했다.
- [렌더러 테스트](../../../../packages/react/test/document.test.mjs)에서 HTML 경계, 인수 한도, 두 번째 영역 거부와 삭제를 확인했다. [Rust](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/local_page.rs)에서는 잘못된 자료·문자열과 태그 이스케이프를 검사했다. WebView 공급자가 없는 단말, TalkBack·VoiceOver 발화, 웹 프로세스의 메모리 반환, 실기기 회전과 네트워크 관찰은 별도다.

## 기존 입력 경로 회귀

- [Vite](gesture/vite/source.json)와 [Rspack](gesture/rspack/source.json) 각각 Android·iOS 10단계와 Android 취소, UiAutomation·XCTest 다중 접촉을 다시 실행했다. Chrome 153으로 수행한 준비 실행은 제외하고 고정된 [Chrome 159의 일곱 단계](gesture/vite/web.json)를 양쪽에서 대조했다. 기존 기본 웹의 교체 도중 클릭 차이는 남는다. 과거 세 묶음은 당시 소스 해시를 유지한다.
- [지연 접근성 요청](../s11-late-action-2026-12-29/README.md) 시험 대리자는 WebKit 컴파일 옵션이 없는 별도 검사다. 갱신한 호스트에서 [버튼 우선](activation/vite-button/result.json)과 [링크 우선](activation/rspack-link/result.json)을 양쪽 번들러로 다시 확인했다. 실제 WebKit을 포함한 여섯 앱의 화면 검사는 위에 구분했다.

## 재현

다른 미리보기 앱이 없는 전용 기기에 avd, sim, SPINON_SIM_DEVICE_SET과 IDB_SOCKET을 지정한다. 루트에서 다음 명령을 실행한다. 웹은 전용 브라우저 세션을 사용한다.

```sh
out=$(mktemp -d)
tool=packages/cli/scripts/local-page
for b in vite rspack
do
  mkdir "$out/$b"
  for p in web android ios
  do
    id=
    if test "$p" = android; then id="$avd"; fi
    if test "$p" = ios; then id="$sim"; fi
    app="$out/$b-$p"
    node packages/cli/src/main.mjs build --platform "$p" --bundler "$b" --project packages/cli/examples/local-page --out "$app"
    node "$tool/run.mjs" "$out/$b/$p" "$p" "$b" "$app" "$id" "$IDB_SOCKET"
  done
done
node "$tool/verify.mjs" "$out"
p=spec/internal/evidence/d01-local-page-2026-12-29
node "$tool/verify.mjs" "$p" --evidence | cmp - "$p/summary.json"
for b in vite rspack
do
  node packages/cli/scripts/gesture/check.mjs "$p/gesture/$b" --verify
done
```
