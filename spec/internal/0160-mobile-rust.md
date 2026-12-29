# 0160 모바일 문서 앱의 Rust 패키지

0.1.0-draft · D08 · [판정 기준](../../plan/d08-rust-inventory.md) · [문서 버전과 원문 고지](../versions.md)

[문서 앱 빌드](../../packages/cli/src/native.mjs)의 일반 의존성 중 Cargo가 선택한 패키지를 이름과 버전별로 표시한다. 같은 패키지를 여러 경로에서 사용해도 한 번만 센다. 선언은 Cargo에 적힌 문자열 그대로다. 스피논 자체의 배포 라이선스는 미정이다.

- Android는 aarch64-linux-android, iOS는 aarch64-apple-ios-sim을 대상으로 한다. 일반 앱은 spinon-ffi의 c04-runtime-gpu, OTA는 c04-runtime-gpu,ota-preview 조합이다. 별도 개발 서버, 설정 저장, 네트워크와 가중 스케줄러 기능은 선택하지 않았다.
- 빌드 전용 패키지, 시험 전용 패키지와 프로시저 매크로는 제외한다. 최종 실행 파일에 남은 코드, 별도로 연결한 V8과 네이티브 라이브러리, JS와 앱 자산은 따로 확인해야 한다. 배포에 필요한 전체 고지와 라이선스 선택은 확정하지 않았다.
- [Cargo.lock](../../Cargo.lock) SHA-256은 `75ff3821c93e4bacb2dab85c34dd0a215ac50dded06c3c8e3c2013a7cf4c77e0`이다. 저장소에 지정한 Rust와 의존성 캐시가 있는 환경에서 `node packages/docs/rust-inventory.mjs --check`로 비교한다. --print는 새 표를 표준 출력에 쓴다.

| 패키지 | 버전 | 출처 | license 선언 | Android | Android OTA | iOS | iOS OTA |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 합계 | 202종 | | | 190 | 191 | 182 | 183 |
| `adler2` | 2.0.1 | crates.io | `0BSD OR MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `allocator-api2` | 0.2.21 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `android_system_properties` | 0.1.6 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `app_units` | 0.7.8 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `arrayvec` | 0.7.8 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `ash` | 0.38.0+1.3.281 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `atomic_refcell` | 0.1.14 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `base64` | 0.22.1 | crates.io | `MIT OR Apache-2.0` | — | 포함 | — | 포함 |
| `bit-set` | 0.10.0 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `bit-vec` | 0.9.1 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `bitflags` | 2.13.2 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `block-buffer` | 0.12.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `block2` | 0.6.2 | crates.io | `MIT` | — | — | 포함 | 포함 |
| `bytemuck` | 1.25.2 | crates.io | `Zlib OR Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `byteorder` | 1.5.0 | crates.io | `Unlicense OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `cfg-if` | 1.0.5 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `codespan-reporting` | 0.13.1 | crates.io | `Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `const-oid` | 0.10.2 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `core_maths` | 0.1.1 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `cpufeatures` | 0.3.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `crc32fast` | 1.5.2 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `crossbeam-deque` | 0.8.8 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `crossbeam-epoch` | 0.9.21 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `crossbeam-utils` | 0.8.23 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `crypto-common` | 0.2.2 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `cssparser` | 0.38.0 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `data-url` | 0.3.2 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `derive_more` | 2.1.1 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `digest` | 0.11.3 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `dlib` | 0.5.3 | crates.io | `MIT` | 포함 | 포함 | — | — |
| `dtoa` | 1.0.11 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `dtoa-short` | 0.3.5 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `either` | 1.18.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `encoding_rs` | 0.8.42 | crates.io | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | 포함 | 포함 | 포함 | 포함 |
| `equivalent` | 1.0.2 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `errno` | 0.3.15 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `euclid` | 0.22.14 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `fdeflate` | 0.3.7 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `flate2` | 1.1.10 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `foldhash` | 0.2.0 | crates.io | `Zlib` | 포함 | 포함 | 포함 | 포함 |
| `font-types` | 0.12.7 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `fontique` | 0.12.0 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `form_urlencoded` | 1.2.2 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `getrandom` | 0.2.17 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `glow` | 0.17.0 | crates.io | `MIT OR Apache-2.0 OR Zlib` | 포함 | 포함 | — | — |
| `gpu-allocator` | 0.28.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `half` | 2.7.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `harfrust` | 0.12.0 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `hashbrown` | 0.16.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `hashbrown` | 0.17.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `html5ever` | 0.40.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `hybrid-array` | 0.4.15 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_casemap` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_casemap_data` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_collections` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_locale_core` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_locale_fallback` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_locale_fallback_data` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_normalizer` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_normalizer_data` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_properties` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_properties_data` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_provider` | 2.3.1 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_segmenter` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `icu_segmenter_data` | 2.3.0 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `idna` | 1.1.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `idna_adapter` | 1.2.2 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `indexmap` | 2.14.2 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `itertools` | 0.14.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `itoa` | 1.0.18 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `jni-sys` | 0.3.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `jni-sys` | 0.4.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `khronos-egl` | 6.0.0 | crates.io | `MIT/Apache-2.0` | 포함 | 포함 | — | — |
| `libc` | 0.2.192 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `libloading` | 0.8.9 | crates.io | `ISC` | 포함 | 포함 | 포함 | 포함 |
| `libm` | 0.2.16 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `linebender_resource_handle` | 0.1.1 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `linux-raw-sys` | 0.12.1 | crates.io | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 포함 | 포함 | — | — |
| `litemap` | 0.8.3 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `lock_api` | 0.4.14 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `log` | 0.4.34 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `markup5ever` | 0.40.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `memchr` | 2.8.3 | crates.io | `Unlicense OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `memmap2` | 0.9.11 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `mime` | 0.3.17 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `miniz_oxide` | 0.8.9 | crates.io | `MIT OR Zlib OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `miniz_oxide` | 0.9.1 | crates.io | `MIT OR Zlib OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `naga` | 30.0.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `naga-types` | 30.0.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `ndk-sys` | 0.6.0+11769913 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `new_debug_unreachable` | 1.0.6 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `num-integer` | 0.1.47 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `num-traits` | 0.2.19 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `num_cpus` | 1.17.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `objc2` | 0.6.5 | crates.io | `MIT` | — | — | 포함 | 포함 |
| `objc2-core-foundation` | 0.3.2 | crates.io | `Zlib OR Apache-2.0 OR MIT` | — | — | 포함 | 포함 |
| `objc2-core-graphics` | 0.3.2 | crates.io | `Zlib OR Apache-2.0 OR MIT` | — | — | 포함 | 포함 |
| `objc2-core-text` | 0.3.2 | crates.io | `Zlib OR Apache-2.0 OR MIT` | — | — | 포함 | 포함 |
| `objc2-encode` | 4.1.0 | crates.io | `MIT` | — | — | 포함 | 포함 |
| `objc2-foundation` | 0.3.2 | crates.io | `MIT` | — | — | 포함 | 포함 |
| `objc2-metal` | 0.3.2 | crates.io | `Zlib OR Apache-2.0 OR MIT` | — | — | 포함 | 포함 |
| `objc2-quartz-core` | 0.3.2 | crates.io | `Zlib OR Apache-2.0 OR MIT` | — | — | 포함 | 포함 |
| `once_cell` | 1.21.4 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `ordered-float` | 5.5.0 | crates.io | `MIT` | 포함 | 포함 | — | — |
| `parking_lot` | 0.12.5 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `parking_lot_core` | 0.9.12 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `parlance` | 0.1.1 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `parley` | 0.12.0 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `parley_data` | 0.12.0 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `parley_emoji` | 0.12.0 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `parley_engine` | 0.12.0 | vendor | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `percent-encoding` | 2.3.2 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `phf` | 0.14.0 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `phf_shared` | 0.14.0 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `png` | 0.18.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `pollster` | 0.4.0 | crates.io | `Apache-2.0/MIT` | 포함 | 포함 | 포함 | 포함 |
| `potential_utf` | 0.1.6 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `precomputed-hash` | 0.1.1 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `presser` | 0.3.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `profiling` | 1.0.18 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `raw-window-handle` | 0.6.2 | crates.io | `MIT OR Apache-2.0 OR Zlib` | 포함 | 포함 | 포함 | 포함 |
| `raw-window-metal` | 1.1.0 | crates.io | `MIT OR Apache-2.0` | — | — | 포함 | 포함 |
| `rayon` | 1.12.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `rayon-core` | 1.13.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `read-fonts` | 0.41.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `renderdoc-sys` | 1.1.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `ring` | 0.17.14 | crates.io | `Apache-2.0 AND ISC` | 포함 | 포함 | 포함 | 포함 |
| `roxmltree` | 0.21.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `rustc-hash` | 1.1.0 | crates.io | `Apache-2.0/MIT` | 포함 | 포함 | 포함 | 포함 |
| `rustc-hash` | 2.1.3 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `rustix` | 1.1.5 | crates.io | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `scopeguard` | 1.2.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `selectors` | 0.41.0 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `serde` | 1.0.229 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `serde_core` | 1.0.229 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `serde_json` | 1.0.151 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `servo_arc` | 0.5.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `sha2` | 0.11.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `simd-adler32` | 0.3.10 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `simdutf8` | 0.1.5 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `siphasher` | 1.0.4 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `skrifa` | 0.44.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `slotmap` | 1.1.1 | crates.io | `Zlib` | 포함 | 포함 | 포함 | 포함 |
| `smallbitvec` | 2.6.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `smallvec` | 1.16.2 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `spinon-core` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-ffi` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-graph` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-image` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-layout` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-ota` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-render` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-render-wgpu` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-runtime` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-style` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-style-to-layout` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-style-to-render` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spinon-text-layout` | 0.1.0 | 스피논 | 미정 | 포함 | 포함 | 포함 | 포함 |
| `spirv` | 0.4.0+sdk-1.4.341.0 | crates.io | `Apache-2.0` | 포함 | 포함 | — | — |
| `stable_deref_trait` | 1.2.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `static_assertions` | 1.1.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `string_cache` | 0.11.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `strum` | 0.28.0 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `stylo` | 0.22.0 | vendor | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `stylo_atoms` | 0.22.0 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `stylo_dom` | 0.22.0 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `stylo_malloc_size_of` | 0.22.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `stylo_static_prefs` | 0.22.0 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `stylo_traits` | 0.22.0 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `swash` | 0.2.10 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `taffy` | 0.15.0 | vendor | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `tendril` | 0.5.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `thin-vec` | 0.2.20 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `thiserror` | 2.0.21 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `tinystr` | 0.8.4 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `to_shmem` | 0.6.0 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `typenum` | 1.20.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `uluru` | 3.1.0 | crates.io | `MPL-2.0` | 포함 | 포함 | 포함 | 포함 |
| `unicode-ident` | 1.0.26 | crates.io | `(MIT OR Apache-2.0) AND Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `unicode-width` | 0.2.2 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `untrusted` | 0.9.0 | crates.io | `ISC` | 포함 | 포함 | 포함 | 포함 |
| `url` | 2.5.8 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `utf8_iter` | 1.0.4 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `void` | 1.0.2 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
| `wayland-sys` | 0.31.11 | crates.io | `MIT` | 포함 | 포함 | — | — |
| `web_atoms` | 0.3.0 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `wgpu` | 30.0.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `wgpu-core` | 30.0.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `wgpu-core-deps-apple` | 30.0.1 | crates.io | `MIT OR Apache-2.0` | — | — | 포함 | 포함 |
| `wgpu-core-deps-windows-linux-android` | 30.0.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |
| `wgpu-hal` | 30.0.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `wgpu-naga-bridge` | 30.0.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `wgpu-types` | 30.0.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | 포함 | 포함 |
| `writeable` | 0.6.4 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `yazi` | 0.2.1 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `yoke` | 0.8.3 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `zeno` | 0.3.3 | crates.io | `Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `zerocopy` | 0.8.59 | crates.io | `BSD-2-Clause OR Apache-2.0 OR MIT` | 포함 | 포함 | 포함 | 포함 |
| `zerofrom` | 0.1.8 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `zerotrie` | 0.2.5 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `zerovec` | 0.11.8 | crates.io | `Unicode-3.0` | 포함 | 포함 | 포함 | 포함 |
| `zmij` | 1.0.23 | crates.io | `MIT` | 포함 | 포함 | 포함 | 포함 |
