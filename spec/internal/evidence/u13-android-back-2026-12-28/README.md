# U10·U13 · Android 시스템 뒤로 가기

2026-12-28 · [계획](../../../../plan/u13-android-back.md) · [앱](../../../../packages/cli/examples/history/App.jsx) · [라우터](../../../api/router.md) · [검사기](../../../../packages/cli/scripts/check-android-back.mjs)

전용 Android 37.1 ARM64 AVD에서 프로덕션 문서 앱을 설치했다. 앱 ID와 전면 상태를 확인한 뒤 OS로 화면 터치와 KEYCODE_BACK을 보냈다. 각 전환에서 프로세스와 전면 앱, OS 트리의 현재 화면 이름을 확인하고 PNG와 JSON을 저장했다. 마지막 전면 이탈은 프로세스 종료나 기록 삭제를 뜻하지 않는다.

- [Vite](vite/result.json)와 [Rspack](rspack/result.json)에서 목록 → 상세 42 → 교체한 상세 43 뒤에 시스템 키로 원래 목록으로 이동했다. 목록 화면은 최초 키와 주소, 순서 있는 두 검색값과 해시를 확인한 뒤에만 처음 목록을 표시한다. 다시 상세 42로 가서 화면의 목록으로 버튼을 누른 경우도 같았다. 목록에서 시스템 키를 누르면 앱이 전면을 떠났다.
- Vite에서 [표식 없음](unmarked/result.json), [버튼 비활성](disabled/result.json), [중복 지정](duplicate/result.json)은 상세 43에서 시스템 키를 눌렀을 때 모두 전면을 떠났다. [변형 생성기](variants.py)가 해당 버튼만 바꾼다.
- [FFI 장면 검사](../../../../crates/spinon-ffi/src/runtime_gpu/tests.rs)는 제출 전, 다른 노드, 화면 번호 불일치, 같은 화면의 중복 요청을 거부한다. Android API 30~32의 호환 콜백과 실기기, 예측형 전환은 실행하지 않았다.

```sh
d=spec/internal/evidence/u13-android-back-2026-12-28
python3 -I -S "$d/verify.py"
for tool in vite rspack; do
  node packages/cli/src/main.mjs build --project packages/cli/examples/history --platform android --bundler "$tool" --out "$OUT/$tool"
  node packages/cli/scripts/check-android-back.mjs "$OUT/$tool" "$OUT/result-$tool" "$SERIAL"
done
python3 -I -S "$d/variants.py" "$OUT/controls"
for mode in unmarked disabled duplicate; do
  node packages/cli/src/main.mjs build --project "$OUT/controls/$mode" --platform android --bundler vite --out "$OUT/build-$mode"
  node packages/cli/scripts/check-android-back.mjs "$OUT/build-$mode" "$OUT/result-$mode" "$SERIAL" "$mode"
done
```

OUT은 새 결과 폴더이고 SERIAL은 검사 앱이 설치되지 않은 전용 AVD의 식별자다. 모든 기기 입력은 이 앱에 한정하고 끝나면 검사 앱을 제거한다.
