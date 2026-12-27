# X19 · 개발 화면에서 요소를 직접 선택한 결과

2026-12-28 KST. [사전 계획](../../../../plan/x19-pick.md), [선택 계약](../../0117-source-locations.md), [예제](../../../../packages/cli/examples/components/App.jsx). Chrome 159, Android 37.1 arm64 AVD, iPhone 17 Pro iOS 26.2 Simulator와 Vite 8.3.1, Rspack 2.2.7을 교차 실행했다. 실기기는 포함하지 않았다.

1. 각 예제 사본에서 dev --pick으로 시작했다. Chrome에서 요소 중앙의 elementFromPoint 결과를 oracle에 기록했다. 브라우저 클릭과 Android adb input tap, iOS idb ui tap을 사용했다.
2. 버튼을 두 번, 입력란과 제목을 한 번씩 눌렀다. Android의 물리 픽셀 좌표는 (415,719), (415,405), (150,235)였고 iOS의 포인트는 (158,296), (158,176), (50,110)이었다. 각 단계에서 inspect tree와 inspect selected 및 같은 세션·revision의 MCP 결과를 observations.json에 남겼다.
3. 여섯 조합 모두 4회씩 올바른 원본 위치를 반환했다. 이전 revision은 STALE이었다. 각 조합에서 선택 전후 PNG가 바이트 단위로 같았고 모바일의 문서·렌더 순번과 제출 시간도 그대로였다. 버튼 문구를 Add에서 More로 고치자 화면이 바뀌고 선택은 해제됐다.
4. 입력 위젯을 제거한 초기 구현에서는 안내 문구까지 사라졌다. 최종 구현에서는 위젯이 터치를 아래로 넘긴다. 일반 dev로 다시 실행한 Chrome·Android(Vite), iOS(Rspack)에서는 97531 입력과 한 번의 증가가 유지됐다. 각 플랫폼의 일반 실행 화면을 control 폴더에 남겼다.

저장소 루트에서 다음 명령으로 원본 태그, 조회 응답, 화면 유지와 교체를 대조한다.

```sh
python3 -I -S spec/internal/evidence/x19-pick-2026-12-28/verify.py
```

두 대상의 Rust 정적 라이브러리를 [llvm-nm으로 검사](symbols.txt)했다. cli-document-preview에서는 controls와 두 inspect 함수가 노출된다. c04-runtime-gpu에서는 세 함수 중 controls만 보인다. 최종 배포 패키지에 대한 검사는 별도다.
