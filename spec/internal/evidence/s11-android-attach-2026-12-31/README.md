# Android 문서 앱의 표면 연결과 보류 결과

2026-12-31 KST · 0.1.0-draft · [비교 계획](../../../../plan/s11-android-attach.md) · [동작 계약](../../0135-document-rotation.md#android의-표면-연결-응답) · [기대값](../../../../packages/cli/scripts/lifecycle/attach/expected.json)

## 관찰

Android 17 API 37 ARM64 전용 AVD에서 창 크기는 1080×2209 물리 픽셀이었다. 수정 전은 b93dde653의 [Activity](https://github.com/ohah/spinon/blob/b93dde653003f12adf9e0d3949e63a4ac8ea06c5/packages/cli/native/SpinonActivity.java)와 [JNI](https://github.com/ohah/spinon/blob/b93dde653003f12adf9e0d3949e63a4ac8ea06c5/packages/cli/native/android.cc)를 사용했다. [수정 전 Vite](before/run.json), [수정 후 Vite](vite/run.json), [수정 후 Rspack](rspack/run.json)에서 각 경로는 별도 앱 실행 한 번과 관찰 아홉 번이다. 각 실행의 첫 버튼 노드는 10이다. 한 번 눌러 1이 된 뒤 같은 호스트에서 연결을 바꿨다.

| 순서 | 이전 동작 | 수정 후 |
| --- | --- | --- |
| 정상 연결 | 연결 직후 결과 두 건을 미리 꺼냄 | 응답 전에는 파일과 권한 결과를 보류하고 성공 후 한 번씩 전달 |
| 너비 0 | 렌더러가 생성을 거절했는데 활성 프레임 번호 2, 보류 0건 | 활성 프레임 번호 0, 입력 대상 0개, 보류 2건 |
| 정상 직후 너비 0 | 앞선 성공 뒤 실패한 표면도 연결 상태로 남음 | 앞선 성공을 무시하고 보류 2건을 유지 |
| 너비 0 요청 직후 결과 도착 | 실패 응답 전 결과 두 건을 모두 꺼냄 | 실패 응답을 받은 뒤에도 두 건을 보류 |
| 성공 응답 전 분리 | 분리 뒤 보류 0건 | 새 연결까지 두 건을 보류 |

수정 전에도 다음 정상 연결에서 두 결과를 반영한 문구가 보였다. 확인한 문제는 실패한 상태에서 프레임 요청을 활성화하고 결과를 일찍 꺼낸 것이다. [처음 세 경로](before/initial.json)의 단독 실패 때 화면 제어 순번은 5였고 다섯 경로로 확장한 뒤에는 6이었다. 두 앱의 실행 코드 지문이 같고 검사 코드가 달랐다. 같은 단계에서 추가 갱신이 일어난 원인은 확인하지 못했다. 검사기는 두 원본의 전체 순번을 따로 확인한다.

수정 후에는 파일 취소 F와 카메라 응답 누락 C가 차례로 한 번씩 표시됐다. 정상 재연결 후 다시 연결해도 1 FC가 유지됐고, 새 버튼 동작은 2 FC가 됐다. 두 번들러의 45단계가 일치했다. [검사 APK](../../../../packages/cli/scripts/lifecycle/attach/AttachCheck.java)는 실제 SurfaceHolder에 크기와 분리 순서를 주입하고 고정한 OS 응답을 전달했다. 분리 신호를 넣은 동안에도 시험용 창 자체는 유효했다. 실제 파일 선택, 권한 대화상자, 자연 발생 빈도, 기기 메모리 해제량과 영구 장치 손실은 측정하지 않았다.

## 원본 앱

[수집기](../../../../packages/cli/scripts/lifecycle/attach/capture.mjs)는 별도 시험 APK와 앱을 같은 임시 키로 서명했다. 서명 전후 앱의 DEX, 네이티브 라이브러리, 매니페스트가 일치했고 검사 클래스는 시험 APK에만 있었다. 두 패키지 삭제 후 [Home 검사](../../../../packages/cli/scripts/lifecycle/attach/home.mjs)는 최초 서명 앱만 설치했다. 첫 수집에서 dumpsys window windows에는 포커스 정보가 없어 좌표 입력 전에 중단했다. 전체 dumpsys window에서 앱 포커스를 확인하도록 고쳤다.

- [Vite](vite/home/home.json)와 [Rspack](rspack/home/home.json) 모두 UIAutomator 버튼 중앙 (421, 270)을 눌렀을 때 0에서 1이 됐다. Home에서 앱 창이 보이지 않았고 같은 프로세스로 돌아와 1을 유지했다. 다시 누르자 2가 됐다. 두 앱에서 값이 같은 버튼의 픽셀이 일치했다. [첫 탭](vite/home/pressed.png) · [복귀](vite/home/returned.png) · [다음 탭](vite/home/fresh.png)
- 앱 상태와 버튼 이미지는 해당 단계의 관찰이다. 화면 패널의 실제 표시 시각이나 전체 접근성 동작은 판정하지 않는다.

## 재현

저장소 루트에서 Node 24.20.0, JDK 17, Android SDK 36과 빌드 도구 36.0.0, [네이티브 빌드 환경](../../../../README.md)을 사용한다. 새 출력 경로와 전용 에뮬레이터를 지정한다. 첫 관찰은 세 경로 시험이며 아래 명령은 다섯 경로를 실행한다. [비교기](../../../../packages/cli/scripts/lifecycle/attach/verify.mjs)는 위의 수정 전 자료와 두 번들러의 고정 기록을 대조한다.

```sh
dir=packages/cli/scripts/lifecycle/attach
for b in vite rspack; do
  node "$dir/capture.mjs" "$out/$b" "$serial" "$b"
  node "$dir/home.mjs" "$out/$b" "$serial"
done
node "$dir/verify.mjs" spec/internal/evidence/s11-android-attach-2026-12-31
```
