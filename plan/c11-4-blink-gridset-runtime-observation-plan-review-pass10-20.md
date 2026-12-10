# C11.4 Blink GridSet 계획 pass10 적대 검토

**검토 대상 plan SHA-256:** `53d85e030ddee16bcdc07e4fd4a1db25bf221ec9f7c2cf6d613df5a1466817bf`

| # | 실패 관점 | 검토 결과 |
|---:|---|---|
| 1 | 계획 변경을 제품 기능 또는 CSS 지원 완료로 오인하는가 | C11.4/C11 미완료, 공식 `78/214`, 계약 `0.1.0`을 유지하고 제품 API 변경이 없다고 명시했다. |
| 2 | Chrome 기준선과 Spinon 결과의 역할이 섞이는가 | Chrome 138,240 scene 기준과 RuntimeSession 3,840 표본을 다른 집합으로 기록했다. |
| 3 | 후보 subset 재생을 3,840 전체 재실행으로 부르는가 | 원본 stdout은 후보 20개만 재생한 결과로 한정하고 전체 표본 재실행을 미실행으로 남겼다. |
| 4 | 20개 값 대조를 원인 규명으로 확대하는가 | actual 재생 일치만 확인하고 Blink/Spinon 단계 원인은 미확정으로 유지했다. |
| 5 | positive control의 크기와 대상이 모호한가 | Uniform endpoint 11,520 scene은 별도 positive control로 분리했다. |
| 6 | 네트워크 없는 profile이 fetch 가능하다고 오인되는가 | 같은 HTTPS URL의 curl 6/`HTTP:000`과 명시 outbound profile의 `HTTP:200`을 대조하고 fetch 성공과 구분했다. |
| 7 | profile과 runner flag가 어긋나 네트워크가 묵시적으로 켜지는가 | 두 mismatch 조합에서 target 실행 전 exit 2로 거부하는 control과 exact rule allowlist를 요구한다. |
| 8 | network mode가 destination allowlist인 것처럼 읽히는가 | `network-outbound`는 모든 destination에 열려 있다고 명시하고 host allowlist가 없음을 기록했다. |
| 9 | network profile이 inbound를 허용하는가 | profile에 inbound allow가 없음을 확인했으나 별도 inbound packet test는 하지 않았다고 분리했다. |
| 10 | network access가 전체 단계에 무심코 유지되는가 | fetch/sync와 필요한 경우 CIPD hooks에만 outbound를 선택하고 GN/build는 write-only를 사용한다. 예상 밖 egress면 중단한다. |
| 11 | broad file-read 허용을 완전한 격리로 표현하는가 | `/Users` 등 deny 경로를 시험했지만 `(allow file-read*)`가 남아 있어 그 외 경로 읽기를 보장하지 않는다고 적었다. |
| 12 | sandbox 도구의 수명·보증을 과장하는가 | `sandbox-exec`가 deprecated이고 host 진단용 결과가 제품 보안 보장은 아니라고 명시했다. |
| 13 | `gclient runhooks`가 임의 코드 실행 단계라는 점을 놓치는가 | `.gclient`, pinned DEPS, hook 명령/CIPD 선언을 hash와 함께 inventory하고 검토 불가 시 hooks를 실행하지 않는다. |
| 14 | 사용자 파일 또는 다른 volume 읽기 경로가 보호되는가 | 논리·물리 Users path, `/Volumes`, Homebrew/local, 알려진 temp 경로의 read-deny를 직접 확인하고 남는 broad read 위험도 기록했다. |
| 15 | 자격 증명이 subprocess 환경으로 상속되는가 | supervisor의 고정 PATH·HOME/TMP/XDG와 최소 환경 구성 및 secret 환경 변수 미전달을 계획에 포함했다. |
| 16 | image 밖 쓰기 또는 임시 cache가 자원 측정에서 빠지는가 | image 밖 write control, image 내 HOME/TMP/XDG, `GIT_CACHE_PATH` unset, `.gclient cache_dir` 검사를 유지했다. |
| 17 | 작은 64 MiB 결과를 대형 image/빌드 크기로 오해하는가 | 64 MiB control은 boundary만 검증했고 52 GiB image, source/DEPS 및 build peak은 미측정이라고 분리했다. |
| 18 | supervisor가 모든 escaped process와 순간 peak을 놓치지 않는다고 가정하는가 | 100 ms/1 s/5 s sampling, 짧은 process 및 PID 재사용 한계를 적고 새 mount control 실패 시 실행을 중단한다. |
| 19 | old-mount 결과를 새 52 GiB mount에 재사용하는가 | image 생성 뒤 mount 경로별 profile/hash/control을 다시 수행하도록 고정했다. |
| 20 | 근거 링크·완료 판정·후속 순서가 모순되는가 | 원본 log와 verifier를 연결하고 fetch/GN/build는 미실행, C11.4/C11은 미완료로 유지했다. |

## 판정

계획은 두 network mode와 단계 경계를 구분하고, broad outbound·broad file-read·deprecated sandbox·process sampling 한계를 숨기지 않는다. 이 검토는 64 MiB control을 52 GiB image나 Chromium tool 동작의 증거로 승격하지 않는다. 계획 변경 병합 뒤에도 새 mount의 자원 재측정·profile/hash·write/read/network/process control 및 hook inventory가 통과해야 source acquisition을 시작한다. 전체 RuntimeSession matrix와 원인 관측은 계속 미완료다.
