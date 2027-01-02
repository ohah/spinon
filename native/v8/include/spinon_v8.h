#ifndef SPINON_V8_H
#define SPINON_V8_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct SpinonV8Runtime SpinonV8Runtime;
enum {
  SPINON_DOCUMENT_CALLBACK_OK = 0,
  SPINON_DOCUMENT_CALLBACK_BUFFER_TOO_SMALL = 1,
  SPINON_DOCUMENT_CALLBACK_INVALID = -1,
  SPINON_DOCUMENT_CALLBACK_REJECTED = -2,
  SPINON_DOCUMENT_CALLBACK_PANIC = -3,
  SPINON_DOCUMENT_CALLBACK_QUOTA_EXCEEDED = -4
};
enum {
  SPINON_V8_MEMORY_PRESSURE_NONE = 0,
  SPINON_V8_MEMORY_PRESSURE_MODERATE = 1,
  SPINON_V8_MEMORY_PRESSURE_CRITICAL = 2
};
typedef void (*SpinonNodeCallback)(void *user_data, int32_t node_id, const char *tag);
typedef void (*SpinonTextCallback)(void *user_data, const char *text);
typedef struct SpinonDocumentOperation {
  // 종류 15는 복제본 초기화 또는 선택을 보존하는 동일 값 대입이다. 빈 값도 지정할 수 있다.
  // 종류 14는 DOM이 입력 하나의 오류 문구만 지정한다. value가 비면 해제한다.
  // 종류 13은 DOM 소유 한 줄 입력의 값과 선택 요청이다. value는 교체 후의 전체 UTF-16 문자열이다.
  // parent_id와 before_id는 새 값에서 시작·끝 위치를 가리킨다. 선택 방향은 none이다.
  // 종류 9는 단일 선택 요청이다. parent_id와 before_id는 시작·끝 위치, name은 방향이다.
  int32_t kind;
  int32_t node_id;
  int32_t parent_id;
  int32_t before_id;
  const uint16_t *namespace_utf16;
  size_t namespace_length;
  const uint16_t *name_utf16;
  size_t name_length;
  const uint16_t *value_utf16;
  size_t value_length;
} SpinonDocumentOperation;
typedef struct SpinonDocumentReceipt {
  uint64_t document_revision;
  uint64_t render_tree_revision;
  uint64_t node_count;
  int32_t changed;
} SpinonDocumentReceipt;
/* C++과 Rust를 함께 빌드하는 내부 ABI다. 출처는 묶음 전체에 적용한다. */
enum { SPINON_WRITER_DOM = 0, SPINON_WRITER_RENDERER = 1 };
typedef int32_t (*SpinonDocumentCommitCallback)(
    void *document_user_data, int32_t writer, const SpinonDocumentOperation *operations,
    size_t operation_count, SpinonDocumentReceipt *receipt,
    char *error_output, size_t error_capacity);
typedef struct SpinonDocumentQuery {
  // 종류 17의 index 0은 비트 1에 현재 값 분리 여부, 비트 2에 초기값과 현재 값이 모두 없는지를 담는다.
  // 종류 17의 index 2는 복제할 현재 값의 존재 여부와 UTF-16 원문을 반환한다.
  // 종류 25와 26은 value의 비트 0, 1, 2에 검사 대상, 값 누락, 앱 오류를 담는다.
  // 26은 검사 대상에 지정한 오류가 있으면 output에 해당 문구도 반환한다.
  int32_t kind;
  int32_t node_id;
  int32_t index;
  const uint16_t *name_utf16;
  size_t name_length;
  uint16_t *output_utf16;
  size_t output_capacity;
} SpinonDocumentQuery;
typedef struct SpinonDocumentQueryResult {
  int32_t exists;
  int32_t value;
  size_t output_length;
} SpinonDocumentQueryResult;
typedef struct SpinonDocumentCollectionStats {
  uint64_t scan_count;
  uint64_t deferred_count;
  uint64_t scanned_handle_count;
  uint64_t live_handle_count;
  uint64_t empty_handle_count;
  uint64_t last_scan_start_ns;
  uint64_t last_scan_duration_us;
  uint64_t wrapper_root_buffer_bytes;
  uint64_t reclaimed_node_buffer_bytes;
  uint32_t runtime_poisoned;
} SpinonDocumentCollectionStats;
typedef int32_t (*SpinonDocumentQueryCallback)(
    void *document_user_data, const SpinonDocumentQuery *query,
    SpinonDocumentQueryResult *result, char *error_output,
    size_t error_capacity);
typedef int32_t (*SpinonDocumentCollectCallback)(
    void *document_user_data, const int32_t *root_node_ids, size_t root_count,
    int32_t *reclaimed_node_ids, size_t reclaimed_capacity,
    size_t *reclaimed_count, char *error_output, size_t error_capacity);

SpinonV8Runtime *spinon_v8_runtime_new(SpinonNodeCallback node_callback,
                                      SpinonTextCallback text_callback,
                                      SpinonDocumentCommitCallback document_commit_callback,
                                      SpinonDocumentQueryCallback document_query_callback,
                                      SpinonDocumentCollectCallback document_collect_callback,
                                      void *user_data,
                                      void *document_user_data);
/* 소유 스레드가 첫 평가 전에 한 번만 설치한다. 실패한 세션은 폐기한다.
   대기 시간은 부호 있는 마이크로초이며 INT64_MAX는 예약 없음이다.
   한 건 실행의 결과는 성공 0, 만료된 작업 없음 1, 오류 -1이다. */
int32_t spinon_v8_runtime_enable_tasks(SpinonV8Runtime *runtime);
// open의 플래그는 하위 비트부터 fatal, ignoreBOM이다. write는 동기 호출이다.
typedef int32_t (*SpinonStringWrite)(void *, const uint8_t *, size_t);
typedef int32_t (*SpinonUrlCallback)(const uint8_t *, size_t, SpinonStringWrite, void *);
int32_t spinon_v8_runtime_enable_url(SpinonV8Runtime *runtime, SpinonUrlCallback callback);
/* 소유 스레드에서만 호출한다. 요청 포인터는 start가 반환할 때까지, user와
 * 두 함수는 runtime_free 반환까지 유효하다. 전송 스레드는 V8에 진입하지 않는다.
 * 요청 시작은 JSON이다. stream이 true이면 reply의 "?"마다 같은 번호로
 * start에 "+"와 바이트 또는 "."와 빈 본문을 한 번 전달한다. */
typedef int32_t (*SpinonNetworkStart)(void *, uint32_t, const uint8_t *, size_t, const uint8_t *, size_t);
typedef void (*SpinonNetworkCancel)(void *, uint32_t);
/* 전송 호스트를 설치한 다음 fetch 객체를 만들기 전에 한 번 설정한다.
   소유 스레드에서 호출 중에만 유효한 바이트를 검사한다. 승인 0, 거절 -1. */
typedef int32_t (*SpinonPngValidator)(const uint8_t *, size_t);
int32_t spinon_v8_runtime_png_validator(SpinonV8Runtime *, SpinonPngValidator);
int32_t spinon_v8_runtime_network_host(SpinonV8Runtime *, void *, SpinonNetworkStart, SpinonNetworkCancel);
/* 같은 요청 번호에 대해 JSON 헤더, "+" 바이트, "." 종료 순으로 전달한다.
 * 본문 없는 상태는 헤더로 끝난다. 빈 메타데이터는 전송 실패다.
 * 소유 스레드에서 호출하고 버퍼는 호출이 끝날 때까지 유효해야 한다. */
int32_t spinon_v8_runtime_network_reply(SpinonV8Runtime *, uint32_t, const uint8_t *, size_t, const uint8_t *, size_t);
/* 설정 요청은 소유 스레드에서 복사한다. user와 submit은 런타임 해제까지 유효하다. */
typedef int32_t (*SpinonSettingsSubmit)(void *, uint32_t, const uint8_t *, size_t);
int32_t spinon_v8_runtime_settings_host(SpinonV8Runtime *, void *, SpinonSettingsSubmit);
int32_t spinon_v8_runtime_settings_reply(SpinonV8Runtime *, uint32_t, const uint8_t *, size_t);
int32_t spinon_v8_runtime_enable_fetch_objects(SpinonV8Runtime *runtime);
typedef struct SpinonDecoderHost {
  void *(*open)(const uint8_t *, size_t, uint32_t, SpinonStringWrite, void *);
  int32_t (*decode)(void *, const uint8_t *, size_t, uint32_t, SpinonStringWrite, void *);
  void (*close)(void *);
} SpinonDecoderHost;
int32_t spinon_v8_runtime_enable_encoding(SpinonV8Runtime *runtime,
                                           const SpinonDecoderHost *host);
// 타이머와 거절 알림 중 먼저 준비된 한 건을 고른다. 보류와 종료는 같은 큐 규칙을 따른다.
int64_t spinon_v8_runtime_timer_delay_us(SpinonV8Runtime *runtime);
int32_t spinon_v8_runtime_run_timer(SpinonV8Runtime *runtime);
/* 작업 큐 설치 직후 호스트가 프레임 신호를 공급할 때만 선택합니다.
   실행 결과는 성공 0, 대기 요청 없음 1, 예외 또는 중단 -1입니다. */
int32_t spinon_v8_runtime_enable_frames(SpinonV8Runtime *runtime);
int32_t spinon_v8_runtime_has_frames(SpinonV8Runtime *runtime);
int32_t spinon_v8_runtime_observes_layout(SpinonV8Runtime *runtime);
/* 전환 이벤트 하나. kind는 run 0, start 1, end 2, cancel 3이고 place는 요소 0, ::before 1, ::after 2입니다.
   property는 UTF-8이며 호출이 끝날 때까지만 유효합니다. elapsed는 초 단위입니다. */
typedef struct SpinonTransitionEvent {
  const char *property;
  size_t property_length;
  double elapsed;
  int32_t node;
  uint8_t kind;
  uint8_t place;
} SpinonTransitionEvent;
// 전환 이벤트를 먼저 차례대로 보낸 뒤 프레임 콜백과 관찰을 실행한다.
int32_t spinon_v8_runtime_run_frame(SpinonV8Runtime *runtime, uint64_t age_us,
                                    const SpinonTransitionEvent *transitions,
                                    size_t transition_count);
// 세션 소유자만 호출한다. 미수집 정보가 없으면 NULL이다.
// 반환 포인터는 다음 회수 또는 런타임 해제 전까지만 유효하다.
const char *spinon_v8_runtime_take_diagnostics(SpinonV8Runtime *runtime);
int32_t spinon_v8_runtime_eval(SpinonV8Runtime *runtime, const char *source);
/* Rust에서 검증한 그래프를 세션 소유 스레드에서 동기적으로 전달한다.
   입력 배열과 UTF-8 바이트는 호출 중에만 유효하다. */
typedef struct SpinonModuleBytes {
  const uint8_t *data;
  size_t len;
} SpinonModuleBytes;
typedef struct SpinonModule {
  SpinonModuleBytes id;
  SpinonModuleBytes source;
} SpinonModule;
typedef struct SpinonImport {
  size_t from;
  size_t to;
  SpinonModuleBytes specifier;
  int32_t dynamic;
} SpinonImport;
typedef struct SpinonModuleGraph {
  const SpinonModule *modules;
  size_t count;
  const SpinonImport *imports;
  size_t import_count;
  size_t entry;
} SpinonModuleGraph;
int32_t spinon_v8_runtime_eval_graph(SpinonV8Runtime *runtime,
                                     const SpinonModuleGraph *graph);
/* 모듈이 연결된 뒤 첫 평가 직전에 세션 소유 스레드에서 호출한다.
   user_data는 런타임 생성 때 받은 포인터다. 콜백은 런타임 해제까지 유효해야 하며
   V8에 재진입하지 않는다. 0은 준비 완료, 음수는 실패다. 지연 모듈의 1은
   다음 프레임에서 재확인한다. 진입 모듈은 대기할 수 없다. */
typedef int32_t (*SpinonModuleActivation)(void *user_data, size_t module_index);
int32_t spinon_v8_runtime_eval_styled_graph(SpinonV8Runtime *runtime,
                                            const SpinonModuleGraph *graph,
                                            SpinonModuleActivation activate);
int32_t spinon_v8_runtime_dispatch(SpinonV8Runtime *runtime, int32_t node_id);
/* 내부 전용. 실행 소유 스레드에서 현재 제출 장면과 같은 문서의 활성 렌더러 대상만 전달합니다. */
int32_t spinon_v8_runtime_activate(SpinonV8Runtime *runtime, int32_t node_id);
/* 내부 전용. 포커스가 문서 밖이면 해당 키는 0이다. selection은 유지 -1, 커서 0, 범위 1이다. */
int32_t spinon_v8_runtime_editor_focus(SpinonV8Runtime *runtime, int32_t node_id,
                                        int32_t from, int32_t to, int32_t selection);
/* 내부 전용. 문서 스레드가 확인한 선택 이동만 예약한다. 범위가 비었으면 expanded는 0이다. */
int32_t spinon_v8_runtime_selection(SpinonV8Runtime *runtime, int32_t node_id, int32_t expanded);
/* 문자열은 이 호출 동안만 빌린다. 길이 단위는 UTF-16 코드 유닛이다. */
int32_t spinon_v8_runtime_dispatch_text(SpinonV8Runtime *runtime, int32_t node_id,
                                        const uint16_t *text, int32_t length);
/* 문서 뷰포트의 세로 위치와 높이를 CSS 픽셀로 전달한다. */
int32_t spinon_v8_runtime_dispatch_viewport(SpinonV8Runtime *runtime, double top, double height);
/* V8가 허용하는 다른 스레드 통지 경로입니다. 성공 0, 잘못된 런타임·단계 -1. */
int32_t spinon_v8_runtime_notify_memory_pressure(SpinonV8Runtime *runtime,
                                                int32_t level);
const char *spinon_v8_runtime_last_error(SpinonV8Runtime *runtime);
const char *spinon_v8_runtime_last_collection_error(SpinonV8Runtime *runtime);
void spinon_v8_runtime_document_collection_stats(
    SpinonV8Runtime *runtime, SpinonDocumentCollectionStats *stats);
int32_t spinon_v8_runtime_was_terminated(SpinonV8Runtime *runtime);
/* TerminateExecution은 V8가 다른 스레드 호출을 허용하는 유일한 취소 경로입니다. */
void spinon_v8_runtime_terminate(SpinonV8Runtime *runtime);
void spinon_v8_runtime_cancel_termination(SpinonV8Runtime *runtime);
void spinon_v8_runtime_free(SpinonV8Runtime *runtime);
uint64_t spinon_v8_current_thread_id(void);

#ifdef __cplusplus
}
#endif

#endif
