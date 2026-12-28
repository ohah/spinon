# E07 · 연속 입력 변경 후 탭 교체와 취소

[계획](../../../../plan/e07-lifecycle.md) · [기존 시나리오와 수집 절차](../s08-touch-2026-12-28/README.md#재현) · [연속 입력](../e07-lifecycle-2026-12-29/README.md) · [검사기](../../../../packages/cli/scripts/gesture/check.mjs)

2026-12-29. Vite 8.3.1과 Rspack 2.2.7의 프로덕션 빌드로 각 플랫폼의 입력을 보냈다. Android 17 API 37.1 ARM64 AVD, iOS 26.2 ARM64 Simulator, macOS 26.5.1의 Chrome 159.0.8154.113을 사용했다.

| 확인 | Vite | Rspack |
|---|---|---|
| Android 화면과 호출 수 | [다섯 단계](vite/android-steps.json) | [다섯 단계](rspack/android-steps.json) |
| Android 이동·직접 취소·다중 접촉 | [주입 결과](vite/android.txt) | [주입 결과](rspack/android.txt) |
| iOS 화면과 호출 수 | [다섯 단계](vite/ios-steps.json) | [다섯 단계](rspack/ios-steps.json) |
| iOS XCTest 두 손가락 탭과 정상 입력 | [결과](vite/ios.txt) | [결과](rspack/ios.txt) |
| Chrome 기본 터치 | [일곱 단계](vite/web.json) | [일곱 단계](rspack/web.json) |
| 고정 입력과 호스트 해시 | [목록](vite/source.json) | [목록](rspack/source.json) |

동일 위치에서 50 ms마다 버튼을 교체한다. 모바일은 교체 중인 버튼의 활성화가 0회이고 새 탭에만 최종 버튼이 1회 실행돼야 한다. 기본 웹은 브라우저의 재지정으로 교체 중인 버튼이 1회 실행돼 SC-INPUT-001 불일치가 남는다. 모바일 두 손가락 탭과 Android의 취소 경로는 0회다. OS가 인수한 모든 프레임, iOS 강제 취소, 중복 종료와 실기기는 확인하지 않았다.

```sh
for b in vite rspack
do
  node packages/cli/scripts/gesture/check.mjs "spec/internal/evidence/e07-touch-2026-12-29/$b" --verify
done
```

이 명령은 고정한 입력 및 네이티브 호스트와 관찰값을 대조한다. 구버전 폴더는 그때의 Android·iOS 소스 해시를 사용한다. PNG는 파일 서명만 확인한다. 녹화와 OS 입력을 반복하지 않는다.
