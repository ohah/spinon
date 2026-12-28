# E08 · 같은 React 입력으로 측정한 V8 시작 비용

[판정 기준](../../../../plan/e08-startup.md) · [생성기와 측정기](../../../../spikes/js-compat/startup/main.cc) · [입력](build.json) · [시작 시각](starts.txt) · [바이너리 식별값](programs.sha256) · [전체 집계](summary.json)

2026-12-29 01:12:47~50 KST에 커밋 `84612f183` 위의 이 변경으로 측정했다. 호스트는 M4 Max, macOS 26.5.1, Xcode 26.2, NDK 27.1.12297006, Node 24.20.0이다. [iOS 26.2 ARM64 Simulator](ios.gn)와 [Android 17 API 37.1 ARM64 16 KiB AVD](android.gn)에서 고정한 V8 15.6.0 (candidate) 정적 라이브러리와 C++20 `-O2` 실행 파일을 사용했다. 두 엔진 모두 추가 명령행 플래그 없이 실행했다. 실기기·첫 화면·앱 콜드 스타트·브라우저 결과는 없다.

## 실행과 생성 비용

아래는 새 Isolate 생성부터 결과 대조까지의 중앙값 / p95이며 단위는 µs다. 각 칸에 새 프로세스 세 개에서 얻은 표본 36개가 있다. 두 준비 회차를 빼고 네 조건의 순서를 한 칸씩 돌려 각각 12회 측정했다. p95는 정렬한 값 중 35번째다. 시간은 같은 행 안에서 비교한다.

| 환경과 원본 3개 | 축소 전 | 축소 후 | 축소 후와 코드 캐시 | 스냅샷 복원 |
|---|---:|---:|---:|---:|
| iOS Vite [1](ios-vite-1.jsonl) [2](ios-vite-2.jsonl) [3](ios-vite-3.jsonl) | 1066 / 1240 | 1047 / 1170 | 786 / 846 | 677 / 767 |
| iOS Rspack [1](ios-rspack-1.jsonl) [2](ios-rspack-2.jsonl) [3](ios-rspack-3.jsonl) | 1105 / 1234 | 998 / 1046 | 781 / 807 | 682 / 705 |
| Android Vite [1](android-vite-1.jsonl) [2](android-vite-2.jsonl) [3](android-vite-3.jsonl) | 1550 / 1851 | 1523 / 1807 | 1240 / 1462 | 1197 / 1541 |
| Android Rspack [1](android-rspack-1.jsonl) [2](android-rspack-2.jsonl) [3](android-rspack-3.jsonl) | 1565 / 1916 | 1416 / 1721 | 1187 / 1469 | 1172 / 1506 |

네 경우 모두 스냅샷 복원 중앙값이 가장 작았다. Android 두 경우의 p95는 코드 캐시 쪽이 작았다. 프로세스 간 변동도 있다. Android Vite에서 첫 프로세스의 캐시 중앙값은 1403 µs이고 마지막은 1198 µs다. 호스트 스케줄링·전력·열 상태를 통제하지 않았고 작은 표본이다. 이 차이를 기기 일반의 성능 차이나 옵션 채택 근거로 확정하지 않는다.

| 환경 | 캐시 생성 µs | 스냅샷 생성 µs | 캐시 바이트 | 스냅샷 바이트 |
|---|---:|---:|---:|---:|
| iOS Vite | 1726 | 3123 | 77936 | 529544 |
| iOS Rspack | 1628 | 3073 | 76952 | 530480 |
| Android Vite | 2877 | 9822 | 77936 | 99969~99988 |
| Android Rspack | 2777 | 10587 | 76952 | 100395~100417 |

생성 비용은 격리 환경 생성·컴파일·초기 실행·직렬화·파기를 포함한 3회 중앙값이다. 직렬화만 잰 `serializeNs`와 `freezeNs`는 각각 그 안에 포함된다. 캐시에는 일치하는 소스도 필요하다. 축소 전후 Vite 36285→23601 바이트, Rspack 46920→23533 바이트다. 빌드 소요는 각 1회다. Rspack의 기본 모듈 번호가 임시 디렉터리 깊이에 따라 변해 이 실험에서만 `moduleIds: 'natural'`로 고정하고 다른 경로에서 네 파일의 바이트 일치를 확인했다.

## 판정과 한계

- `ns`는 Isolate, 컨텍스트 진입, UTF-8 변환을 포함한 컴파일, 초기 실행, 확인 함수 호출과 결과 대조, 전체 순서다. 스냅샷은 초기화가 끝난 컨텍스트를 복원하므로 컴파일·초기 실행은 `null`이다. V8 플랫폼 초기화, 호환 키 선택, 입력 파일 읽기, 파기와 로그 출력은 전체 값에서 제외했다. 코드 캐시는 최상위 실행 후 만들었다. 확인 함수 첫 호출 비용은 포함했다.
- 12개 프로세스에서 확인한 본 측정 576건, 준비 96건, 별도 실패 경로 204건 모두 256개 요소와 새 인수의 예상 결과를 반환했다. 같은 컨텍스트에서 다시 호출하면 예외가 나도록 만들고 Node에서도 이를 확인했다. 측정에 사용자 상태·시계·난수·외부 참조·GPU·프레임워크 마운트는 없다.
- 메타데이터 8필드 각각의 불일치 시도 192건에서 캐시와 스냅샷을 사용하지 않고 축소 소스를 실행했다. 별도 12건은 소스 끝에 공백을 더해 같은 프로세스의 코드 캐시를 V8이 거부하고 컴파일한 결과다. 같은 길이의 다른 소스까지 V8이 검사한다고 가정하지 않는다.
- 원본은 캐시 호환 판정 0과 스냅샷 버전 유효를 확인했다. 고정 V8 revision의 `src/snapshot/code-serializer.h`와 `src/snapshot/snapshot.cc`에 따라 각각 복사본의 바이트 4와 16에서 버전 필드만 바꾸면 판정 2와 무효를 얻었다. 이 복사본을 역직렬화하지 않았다. 다른 V8 릴리스 간 실제 교환은 검증하지 않았다. 플랫폼별 태그도 달랐다. 실험용 메타데이터 검사는 배포 무결성 보장이 아니다. 제품 런타임이나 OTA에 캐시 저장·교환 기능을 켜지 않았다.

## 재현

저장소 루트에서 고정 의존성, V8 두 빌드, 부팅한 전용 시뮬레이터와 AVD를 준비한 뒤 실행한다. 기본 기기 집합 외에는 `SPINON_SIM_DEVICE_SET`에 해당 디렉터리를 둔다. 생성한 데이터는 각 프로세스 안에서 폐기한다.

```sh
root=$(mktemp -d)
bash spikes/js-compat/build-engine.sh "$root/bin" --startup
bash spikes/js-compat/startup/run.sh "$root/bin" "$root/results" "$serial" "$udid"
node spikes/js-compat/startup/summarize.mjs "$root/results" > "$root/results/summary.json"
node spikes/js-compat/startup/check.mjs "$root/results"
node spikes/js-compat/startup/check.mjs spec/internal/evidence/e08-startup-2026-12-29
```

마지막 두 명령은 원본에서 집계를 재생성하고 임시 복사본으로 버전·채택 여부·측정 순서·비용·결과·누락과 중복을 바꾼 13가지 실패를 확인한다.
