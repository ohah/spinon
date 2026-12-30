# D04 · 같은 서명으로 설치 공간과 복구 확인

2026-12-30 KST · 0.1.0-draft · [사전 조건](../../../../plan/d04-staging-limit.md) · [앱 설정](../../0133-ota-gpu.md#앱별-설치-공간) · [저장 규칙](../../0119-ota-storage.md)

macOS ARM64에서 Node 24.20.0과 Rust 1.100.0으로 React 문서 앱을 빌드했다. Android 17 ARM64 AVD와 iOS 26.2 ARM64 Simulator에 각각 Vite와 Rspack 앱을 설치했다. 앱마다 전송 한도는 327,680바이트, 설치할 때 새로 쓸 공간은 655,360바이트로 지정했다. 아래 크기의 단위는 바이트다.

| 실행 기록 | 묶음 전체 | 전송한 객체의 원본 합계 | 기기에 미리 둔 객체 | 나머지 객체와 그래프 |
| --- | ---: | ---: | ---: | ---: |
| [Vite Android](vite/android/result.json) | 233,300 | 1,096,265 | 721,003 | 378,133 |
| [Vite iOS](vite/ios/result.json) | 233,292 | 1,096,265 | 721,003 | 378,125 |
| [Rspack Android](rspack/android/result.json) | 248,675 | 1,178,286 | 721,028 | 461,398 |
| [Rspack iOS](rspack/ios/result.json) | 248,667 | 1,178,286 | 721,028 | 461,390 |

마지막 열은 [후보 명세](rspack/android/B-manifest.json)에 있는 전체 객체에서 미리 둔 객체를 한 번 빼고 명세 파일 길이를 더한 값이다. 전송에서 재사용한 내장 객체도 처음 디스크에 쓰면 이 열에 포함한다. 상태 레코드와 블록 올림은 별도다. [설치기 경계 시험](../../../../crates/spinon-ota/tests/recovery/space.rs)은 레코드만 남은 경우까지 한 블록의 경계와 한 바이트 부족을 대조한다.

## 설치 전후

[수집기](../../../../packages/cli/scripts/check-ota-app.mjs)가 같은 앱을 멈추고 같은 B 파일을 세 번 전달했다. 각 실행에서 [파일 검사](../../../../packages/cli/scripts/ota-staging-control.mjs)는 설치 직전에 기기에서 다시 읽은 전송 파일의 길이와 해시, 설치 전후 graphs와 objects의 각 파일 길이와 해시를 보관한다.

1. 파일이 없는 첫 시도에서는 큰 객체 하나만으로 한도를 초과했다. [기존 A](vite/android/empty.png)가 실행됐고 객체와 그래프 디렉터리는 계속 비어 있었다.
2. 같은 길이와 이름을 가진 파일의 첫 바이트만 바꿨다. [두 번째 A](vite/ios/damaged-tap.png)에서도 이 파일은 그대로였고 추가 객체와 그래프가 없었다. 두 시도 모두 전송 파일은 사라지고 최고 순번 0, 시험 상태 해제, 빈 실패 보고를 유지했다.
3. [정확한 파일](rspack/ios/result.json)로 교체하자 같은 서명으로 순번 1을 사용했다. B의 전체 객체와 그래프가 명세에 일치했다. [첫 B](rspack/android/signed.png)에서 버튼을 눌러 지연 모듈 실행과 [준비 표시](rspack/android/signed-tap.png)를 확인했다. 다시 시작해도 B였다.
4. 위조와 재전송 뒤에도 B를 유지했다. JS 예외, 실행 시간 초과, 시험 중 종료를 거쳐 B로 돌아왔다. 세 실패 보고의 순번은 각각 4, 6, 8이었다. 이후 여백만 바꾼 후보를 9로 확정하고 상태 파일 손상 시 내장 A를 확인했다.

## 다시 검사하기

전용 가상 기기와 idb 연결이 있는 환경에서 SPINON_SIM_DEVICE_SET을 지정한다. OUT은 새로 만든 빈 작업 디렉터리다. 실제 기기 저장소를 채우는 절차는 없다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-ota-app.mjs "$OUT/$bundler" "$ANDROID_ID" "$IOS_ID" "$IDB_SOCKET" "$bundler" staging
done
mkdir "$OUT/records"
node packages/cli/scripts/verify-ota-staging.mjs "$OUT/records" --record "$OUT"
```

수집할 때 [설치물](vite/ios/build.json)에서 두 한도가 포함된 설정을 한 번만 찾고 B 파일과 손상 전후 객체를 대조한다. 실행 파일과 개발 키 자료는 게시하지 않는다. 다음 명령은 보관한 원본의 화면 100개와 상태, 객체 재사용 내역을 확인한다. [검사기](../../../../packages/cli/scripts/verify-ota-staging.mjs)는 크기, 저장 전후 파일, 실패 보고와 활성화 순서 등을 앱마다 24가지로 바꾼 사본을 모두 거부했다.

```sh
node packages/cli/scripts/verify-ota-staging.mjs spec/internal/evidence/d04-staging-limit-2026-12-30
```

기록 재검사만으로 앱을 재실행하거나 설치물의 내장 설정을 다시 읽지 않는다. 운영 서버 다운로드, 실제 디스크 고갈, 최종 표시 시점과 실기기는 확인하지 않았다.
