# C11.4 Chromium fetch 경로·저장 공간 계획 PR diff 검토

**기준:** `main` / `origin/main` `d1f2038be3635f2d7426d0f5856c50393c3f2a8e`

**대상:** `plan/c11-4-blink-gridset-runtime-observation.md`, 계획 검토 pass08, `spec/STATUS.md`

| # | 적대적 관점 | 결과 |
|---:|---|---|
| 1 | 제품 코드나 fixture 변경이 문서 PR에 섞였는가 | 변경 범위는 계획·상태·검토 자료로 제한한다. |
| 2 | 계획이 Blink 관측 완료로 표시되는가 | 진단은 미완료이며 다음 gate가 남아 있다고 유지한다. |
| 3 | C11.4 또는 C11 완료 체크가 바뀌는가 | 두 항목 모두 미완료 상태다. |
| 4 | 공식 완료 수가 바뀌는가 | `78/214`를 그대로 둔다. |
| 5 | 내부 계약 버전이 바뀌는가 | `0.1.0`을 유지한다. |
| 6 | 약 30 GB 값이 고정 revision 공식 출처에 연결되는가 | 링크가 Chromium macOS 안내의 pinned revision을 가리킨다. |
| 7 | 약 30 GB가 필수 cache 요구량으로 오독되는가 | `--git-cache`의 선택형 대략치로만 적는다. |
| 8 | 추정값이 정확한 byte 측정으로 표현되는가 | 공식 안내의 약값이라는 한계를 쓴다. |
| 9 | mirror 대상 범위를 오해시키는가 | 가져오는 저장소들을 공유 Git object mirror에 두는 옵션으로 한정한다. |
| 10 | shared cache 크기와 working tree를 합쳐 계산하는가 | object cache와 작업 트리를 구분한다. |
| 11 | source/DEPS working tree bytes를 측정했다고 주장하는가 | 두 값은 미측정으로 남는다. |
| 12 | `gclient runhooks`의 CIPD/toolchain 공간을 빠뜨리는가 | 별도 예산 항목으로 추가했다. |
| 13 | build output/intermediate peak을 cache 크기로 대신하는가 | target clean build peak은 별도 미측정이다. |
| 14 | 보존할 binary·trace가 예산에서 누락되는가 | 보존 artifact 크기를 별도 항목으로 둔다. |
| 15 | local reserve가 없는 상태로 fetch gate를 여는가 | fetch·GN·build gate를 닫아 둔다. |
| 16 | 전체 history를 생략하는 이유가 계획 범위와 맞는가 | 고정 revision source 조사에 history가 필요하다는 주장을 두지 않는다. |
| 17 | `--no-history`가 source/DEPS를 생략하는 것으로 기술되는가 | history만 생략하며 source/DEPS 예산은 남는다고 명시한다. |
| 18 | `--nohooks`가 CIPD/toolchain 확보까지 끝냈다고 오독되는가 | hooks는 별도 gate 이후 실행하도록 한다. |
| 19 | pinned source revision 지정이 모호한가 | `src@<revision>` 형식과 로컬 depot_tools의 `--revision` 도움말을 대조했다. |
| 20 | fetch 명령이 현재 실행 허가처럼 보이는가 | 모든 fetch 명령을 resource gate 통과 뒤 단계로 배치한다. |
| 21 | source checkout이 Spinon repository 안에 생성되는가 | checkout은 Spinon 바깥의 고유 경로에 둔다. |
| 22 | Chromium revision이 변경되는가 | pinned commit `6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f`를 유지한다. |
| 23 | GN target이 바뀌는가 | `//content/shell:content_shell`을 유지한다. |
| 24 | `out` 디렉터리 또는 GN args가 바뀌는가 | `out/C11BlinkObserve`와 기존 args를 유지한다. |
| 25 | macOS arm64 자료에 다른 OS 수치를 섞는가 | 다른 OS·revision의 footprint를 예산값으로 가져오지 않는다. |
| 26 | 72.80 GiB/78.17 GB가 새 측정인 것처럼 쓰이는가 | pass03에 기록된 표본이라고 표시한다. |
| 27 | pass08 검토가 수정된 계획 바이트와 연결되는가 | 검토 파일의 hash가 변경된 계획 SHA-256과 일치한다. |
| 28 | 기존 pass07 검토가 덮이거나 제거되는가 | pass07은 보존하고 pass08을 별도로 추가한다. |
| 29 | 상태 대장의 새 계획 검토·PR diff 링크가 존재하는가 | 파일 경로와 내부 상대 링크 대상을 확인한다. |
| 30 | PR 범위·언어·배포 링크가 규칙과 맞는가 | 설명은 한국어이며 Tailnet URL과 GitHub Pages 배포는 추가하지 않는다. |

## 판정

선택형 Git cache estimate, source/DEPS·CIPD/hooks, build peak, 보존 artifact 및 reserve를 서로 다른 예산 항목으로 분리했다. 제한 fetch 경로를 계획에 기록했지만 현재 측정 공백은 해소하지 못했으므로 C11.4 완료나 Chromium fetch 허가를 주장하지 않는다.
