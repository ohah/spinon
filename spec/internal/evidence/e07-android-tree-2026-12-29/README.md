# E07 · Android 회전 중 사라진 장면 읽기

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/e07-android-tree.md) · [모바일 조사 계약](../../0113-document-inspect.md#회전-중-제출-취소)

## 실제 실행

Android 17 API 37.1 ARM64 AVD의 [장시간 시도](interrupted.json)는 14회 회전과 56회 탭을 마쳤다. 다음 회전에서 CLI가 DEVICE로 종료했다. 09시 54분 34초의 기기 기록에서 회전 명령, trace.txt 확인, pidof, trace.txt.tree 읽기와 앱 제거가 순서대로 보였다. 당시 수집기는 실패한 명령의 표준 오류를 기록하지 않아 정확한 원인은 미확정이다. 이 시도는 장시간 성공 횟수에 넣지 않는다.

## 통제한 재현

[문서 호스트](../../../../packages/cli/native/document_preview.h)는 제출을 취소할 때 파일을 제거한다. [비교 시험](../../../../packages/cli/test/android-tree.test.mjs)은 별도 폴더에서 test 명령이 파일을 찾은 직후 지우도록 했다. 원래 사용한 명령은 아래와 같다.

```sh
if test -f files/trace.txt.tree; then head -c 65537 files/trace.txt.tree; fi
```

- macOS ARM64 Node 24.20.0의 sh와 같은 AVD의 sh에서 기존 읽기가 종료 코드 1과 No such file or directory를 반환했다. [변경한 명령](../../../../packages/cli/src/native.mjs)은 두 환경에서 빈 표준 출력과 종료 코드 0을 반환했다. AVD의 셸은 열기 실패를 표준 오류에도 남겼다.
- 이미 연 파일은 읽기 명령의 종료 상태를 그대로 사용한다. macOS에서 파일을 남긴 경우와 도중에 지운 경우 모두 일부 내용을 출력하고 42로 실패하게 했다. 두 경우 모두 종료 코드 42다. 상한보다 큰 파일은 65,537바이트까지만 전달하고 [파서](../../../../packages/cli/src/tree.mjs)가 거절한다.
- `node --test packages/cli/test/android-tree.test.mjs`로 셸 조건을 재현한다. 원격 기기 연결·부팅·다른 프로세스 소유권 오류는 이 조건에서 복구하지 않는다. 열기 실패 직후 다른 파일이 생기는 경우도 계속 오류일 수 있다.
