# 빌드 파일 분석

**제안 0.1.0-draft** · X20 · 첫 공식 지원 버전 미정

[저장소의 개발 CLI](cli.md)에서 `analyze --project <경로> --platform web|android|ios --bundler vite|rspack --out <새 디렉터리> [--json]`를 실행한다. 플랫폼은 web, 번들러는 vite, 프로젝트는 현재 디렉터리가 기본이다. Node 24와 Bun 워크스페이스 의존성이 필요하다.

```sh
node packages/cli/src/main.mjs create demo
node packages/cli/src/main.mjs analyze --project demo --platform android --bundler rspack --out report --json
```

[명령](../../packages/cli/src/main.mjs)은 JS development 번들 한 개와 원본 소스맵, 웹일 때 HTML을 생성한다. 일반 보고서 report.json과 별도로 [분석기](../../packages/cli/src/analysis.mjs)가 analysis.json을 쓴다. 성공 시 종료 코드 0과 동일한 JSON을 반환한다. `--json`에서는 CLI의 data에 담는다. 앱 실행이나 네이티브 빌드가 없으므로 Android SDK와 Xcode가 없어도 JS를 분석할 수 있다.

- schemaVersion은 정수 1이다. platform·bundler·mode가 대상을 구분한다. files는 이름 name, kind, 압축 전 원본 bytes와 소문자 sha256을 포함한다. totals에는 javascript·stylesheet·image·font·sourceMap·html마다 count와 bytes가 있다. 빈 종류는 둘 다 0이다.
- 최상위 bytes는 소스맵을 포함한 파일 크기 합계다. 보고서 자체는 제외한다. 설치 크기나 전송량과 다르다. stages.bundleMs는 컴파일 호출부터 반환까지, writeMs는 출력 디렉터리와 번들·소스맵·일반 보고서 저장까지의 단조 시계 경과 시간이다. 분석 JSON 자체의 기록과 명령행 준비는 제외한다.
- 기존 경로를 덮어쓰지 않는다. 인자 오류 2, 프로젝트·저장 실패 3, 도구 오류 4, 컴파일·분석 실패 6을 사용한다. 실패한 디렉터리에 일부 파일이 남을 수 있다. 소스맵과 분석 자료는 로컬에서 관리하며 앱에 포함하지 않는다.
- 일반 프로젝트는 현재 CLI의 단일 JS 경로를 따른다. 다중 청크·CSS·에셋은 별도 [C02 분석 실행기](../../spikes/css-bundler/analyze-local-graph.mjs)에서 같은 형식을 사용한다. 전용 디렉터리에서 고정 의존성을 설치한 후 `node analyze-local-graph.mjs vite ios ./capture`를 실행한다. 이 개발 도구는 production 모드 fixture의 수집·검증과 그래프 저장 시간을 재며, 실행 자원만 집계하므로 map은 0이다. 공유 콘텐츠는 논리 파일별로 센다.

[확인한 여덟 결과](../internal/evidence/x20-analysis-2026-12-28/README.md)는 개발 호스트에서 수집했다. 실제 기기 프레임, 네이티브 패키지, 임의의 사용자 프로젝트에서 다중 청크 분석은 아직 검증하지 않았다.
