# C11.4 자원 감독기 네트워크·격리 검증

## 목적과 판정

Chromium 원인 관측 계획의 다음 단계 전에, 파일 쓰기 경계·네트워크 예외·종료 감독기를 작은 별도 APFS image에서 확인했다. 이 evidence는 host 도구의 제한된 사전 검증이다. 제품 sandbox, 완전한 보안 격리, Chromium fetch 성공 또는 C11.4 구현 완료를 뜻하지 않는다.

계획에서 사용하던 쓰기 전용 profile은 `chromium.googlesource.com` DNS/HTTPS를 막아 `curl` 6 / `HTTP:000`으로 끝났다. 네트워크 profile은 그 profile에 `network-outbound` 규칙만 더해 같은 URL에 `HTTP:200`을 받았다. 이 규칙은 목적지별 allowlist가 아니며 outbound 목적지를 제한하지 않는다. profile에는 `network-inbound` 허용 규칙이 없다. inbound 연결 자체를 시도하는 별도 packet test는 하지 않았다.

처음의 broad profile도 그대로 보존한다. 이후 profile은 `/Users`, `/System/Volumes/Data/Users`, `/Volumes`, `/opt/homebrew`, `/usr/local`, `/private/var/folders`, `/private/var/tmp` 및 실행 image 바깥의 `/private/tmp` 읽기를 명시적으로 거부한다. image 내부 읽기·쓰기는 허용하고 image 밖 쓰기는 거부한다. **profile에 `(allow file-read*)`가 남아 있으므로 이 deny-list에 포함되지 않은 host 경로는 읽힐 수 있다.** `sandbox-exec`도 macOS에서 deprecated이며, 이 결과를 강한 보안 경계로 확대하지 않는다.

새 profile에서 직접 control과 감독기 control을 모두 통과했다. 사용자 홈의 논리 경로와 Data-volume 물리 경로, 다른 볼륨, image 밖 임시 경로 읽기는 거부됐다. image 안 쓰기는 성공했고 밖 쓰기는 실패했다. network profile의 HTTPS control은 성공했고 write-only profile의 DNS control은 실패했다. `--network-outbound`와 profile이 맞지 않는 두 조합은 대상 실행 전에 exit 2로 거부됐다. 실행 환경은 정확히 10개 고정 변수만 포함하고 HOME/TMP/XDG는 image 내부이며 Homebrew 경로와 host credential 변수는 없었다. report 쓰기 실패는 감독기 exit 1과 잔존 process 0으로 확인했다. 테스트한 `setsid` 자식은 두 mode에서 부모 종료 뒤 발견되어 정확한 PID 종료 요청을 받았고 최종 잔존 process는 0이었다. 이는 이 probe에 대한 결과이며 모든 daemon·짧은 process를 놓치지 않는 증명은 아니다.

그에 따라 Chromium 도구는 아직 실행하지 않았다. 다음 실행 전에도 같은 mount 경로에 맞춘 profile·hash, host 여유 공간, image 상한과 process 감시를 새로 확인해야 한다. fetch 계열 단계에서만 명시적으로 network mode를 고를 수 있도록 계획을 보정한다. GN generation과 로컬 build는 write-only profile을 사용하고, 예상치 못한 network 접근이 필요하면 즉시 멈춰 계획을 다시 검토한다. `fetch`, `gclient sync`, CIPD를 내려받는 `gclient runhooks`는 outbound가 필요할 수 있으나, 이 control은 그 도구들 자체를 실행하지 않았다.

## RuntimeSession 후보 재생

2026-12-09 기준선의 후보 mismatch 20개를 대상으로 임시 진단 테스트를 한 번 실행한 원본 stdout을 보존했다. 독립 verifier가 각 `sampleIndex`, scene, item, component, 기록 actual, 재생 actual, Chrome expected, LayoutUnit 차이를 후보 JSON과 대조해 20/20 일치를 확인했다. 분포는 `+1 LU` 14개와 `-1 LU` 6개다. 공개 저장소에 개인 경로를 싣지 않도록 보존 stdout의 Cargo 컴파일 행에서 절대 workspace 경로만 `$WORKSPACE`로 치환했다. 후보 기록 행은 바꾸지 않았다.

이 재생은 mismatch 후보 20개만 다룬다. 3,840 RuntimeSession 표본 전체 재실행이 아니고 138,240 전체 scene 실행도 아니다. 임시 collector 소스는 보존되지 않았으며 mismatch 원인도 확정하지 않았다. 임시 수정했던 세 test source는 기록된 SHA-256으로 현재 tree에서 복구 상태를 확인했다. 실행 명령은 [`replay-command.txt`](replay-command.txt), 원본은 [`logs/runtime-candidate-replay-pass01.raw.log`](logs/runtime-candidate-replay-pass01.raw.log)이다.

## 재검증

저장소 루트에서 다음 명령이 profile hash·network mode·쓰기/읽기 marker·process 종료 보고·20개 candidate 기록과 원본 source hash를 확인한다.

```sh
python3 spec/internal/evidence/c11-4-gridset-observation-network-controls-2026-12-10/verify_evidence.py
```

요약은 [`logs/verification-summary.json`](logs/verification-summary.json)에 있다. Supervisor, profile, 원본 report와 command log는 이 디렉터리에 보존했다. broad profile 기록은 `profiles/` 아래에 분리했다.

새 계획 변경 검토는 [`계획 pass10 20관점 검토`](../../../../plan/c11-4-blink-gridset-runtime-observation-plan-review-pass10-20.md), 보정된 감독기 검토는 [`resource guard pass05 20관점 검토`](resource-guard-review-pass05-20.md), 이 PR 변경 검토는 [`PR diff 30관점 검토`](pr-diff-review-pass01-30.md)에 기록했다. 계획과 감독기 검토는 각각 서로 다른 대상 hash를 갖는다.

## 범위 밖

- Chromium `fetch`, `gclient sync`, CIPD `runhooks`, GN 또는 Content Shell build
- 실제 Chromium 도구가 이 sandbox에서 쓰는 모든 경로·캐시를 준수한다는 증명
- outbound host allowlist, inbound packet test, 모든 host-readable 경로 차단
- 52 GiB image 생성, Chromium source/DEPS 크기, build peak 및 reserve
- 3,840 전체 RuntimeSession matrix, 138,240 scene 전체 RuntimeSession, 원인 규명
- WPT 적합성, 제품 지원 범위, C11.4/C11 완료
