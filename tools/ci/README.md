# 저장소 회귀 검사

D06 · 0.1.0-draft · [비교 기준](../../plan/d06-host-regression.md) · [로컬 확인](../../spec/internal/evidence/d06-regression-2026-12-29/README.md)

[프로젝트 도구](../../mise.toml)를 설치하고 저장소 루트에서 실행한다.

```sh
mise exec -- bun install --frozen-lockfile --ignore-scripts
mise exec -- bun run test:ci
```

[GitHub Actions](../../.github/workflows/regression.yml)는 main 갱신, main 대상 PR과 수동 요청에서 같은 [명령](regression.sh)을 실행한다. 읽기 권한으로 체크아웃하며 배포 경로와 분리한다. 도구 버전이 다르거나 중간 명령이 실패하면 해당 단계에서 멈춘다. Rust와 JS의 빌드 의존성은 Cargo.lock과 bun.lock에 고정한다. 로컬 발행과 수신 검사는 일회용 임시 디렉터리와 개발 키, 루프백 HTTP 서버를 사용한다.

| 단계 | 성공의 의미 |
| --- | --- |
| Rust | 코어의 문서 소유권·회수, 스타일 계산, 그래프, 개발용 발행과 OTA 설치·복구의 테스트 통과 |
| Bun과 Node | 문서 묶음, 입력과 터치 처리, React 렌더러, 플랫폼 모듈, 업데이트 대상·서명과 실제 로컬 발행·수신 확인 |
| [적합성 검사](../../spec/0009-conformance-scenarios.md) | 저장한 자료와 비교기 재현, 손상·누락 검출 및 엄격 판정의 알려진 차이 확인 |

저장한 결과를 재현해도 엄격 판정에는 실패·부분 검증·판정 차단이 남을 수 있다. `bun run test:conformance --strict`의 종료값은 모든 해당 항목이 일치하면 0, 자료나 실행 오류면 1, 알려진 명세 차이 또는 차단이 있으면 2다. 예상하지 않은 판정 변화는 회귀 검사에서 따로 확인한다.

새 모바일 빌드와 가상 기기 입력은 [DOM 앱 일괄 검사](../../spec/0009-conformance-scenarios.md#dom-앱-일괄-검사)로 실행한다. 실기기 GPU 표시와 OS 입력, 장시간 누수, 실제 배포 키와 서버를 사용한 복구는 여전히 별도 검증 대상이다.
