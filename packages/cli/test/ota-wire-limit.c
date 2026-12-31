// 개발 발행 도구에서 만든 전송 파일을 앱의 실제 C 호출 경계로 보낸다.
#include "spinon_ffi.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include "spinon_v8.h"

// 호스트는 설치까지만 호출한다. V8 세션을 열거나 종료하는 경로로 들어가면 실패다.
void spinon_v8_runtime_terminate(SpinonV8Runtime *runtime) {
    (void)runtime;
    abort();
}

#ifdef NDEBUG
#error "설치 검사의 단언을 꺼서는 안 됩니다"
#endif

typedef struct {
    FILE *file;
    size_t remaining;
    size_t eof;
} Body;

static int32_t part(void *opaque, uint8_t *output, size_t capacity) {
    Body *body = opaque;
    assert(output && capacity && capacity <= 65536 && capacity <= body->remaining);
    size_t n = fread(output, 1, capacity < 317 ? capacity : 317, body->file);
    assert(!ferror(body->file));
    if (!n) {
        assert(feof(body->file));
        body->eof++;
    }
    body->remaining -= n;
    return (int32_t)n;
}

int main(int argc, char **argv) {
    assert(argc == 15);
    SpinonOtaConfig config = {
        .builtin = {argv[1], argv[2], argv[3], argv[4], argv[5], "main"},
        .root = argv[6],
        .channel = argv[7],
        .data_version = argv[8],
        .key_id = argv[9],
        .timeout_ms = 10000,
    };
    assert(fread(config.public_key, 1, 32, stdin) == 32 && fgetc(stdin) == EOF);
    SpinonOta *ota = spinon_ota_open(&config);
    assert(ota && spinon_ota_builtin_only(ota) == 0);
    FILE *file = fopen(argv[10], "rb");
    assert(file && fseek(file, 0, SEEK_END) == 0);
    long size = ftell(file);
    assert(size > 16 && size < 276824064);
    assert(spinon_ota_set_wire_limit(NULL, 1) == -1);
    assert(spinon_ota_set_wire_limit(ota, 276824064) == 0);
    // 두 후보에는 실제 객체도 들어 있다. 첫 객체를 요청하거나 끝을 확인해도 실패한다.
    long headers[2];
    for (int i = 0; i < 2; i++) {
        FILE *wrong = fopen(argv[11 + 2 * i], "rb");
        long header = strtol(argv[12 + 2 * i], NULL, 10);
        assert(wrong && header > 0);
        Body bad = {wrong, (size_t)header, 0};
        assert(spinon_ota_install_stream(ota, part, &bad, 10000) == -1);
        headers[i] = ftell(wrong);
        assert(headers[i] == header && !bad.remaining && !bad.eof);
        assert(fclose(wrong) == 0);
    }
    size_t limits[] = {1, 7, (size_t)size - 1, (size_t)size};
    for (size_t i = 0; i < sizeof(limits) / sizeof(limits[0]); i++) {
        size_t limit = limits[i];
        assert(spinon_ota_set_wire_limit(ota, limit) == 0);
        assert(spinon_ota_set_wire_limit(ota, 0) == -1);
        assert(spinon_ota_set_wire_limit(ota, 276824065) == -1);
        assert(spinon_ota_set_wire_limit(ota, UINT64_MAX) == -1);
        rewind(file);
        Body body = {file, limit + 1, 0};
        int status = spinon_ota_install_stream(ota, part, &body, 10000);
        int exact = limit == (size_t)size;
        assert(status == (exact ? 0 : -10));
        assert(body.eof == (size_t)exact && body.remaining == (size_t)exact);
        assert(ftell(file) == (long)limit + !exact);
    }
    assert(fclose(file) == 0);
    spinon_ota_close(ota);
    printf("wire=%ld rejected=3 id=%ld feature=%ld installed=1\n", size, headers[0], headers[1]);
    return 0;
}
