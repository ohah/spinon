// V8 세션 소유자에서만 호출한다. 입력 슬라이스와 출력 문자열은 호출 밖에 보관하지 않는다.
use encoding_rs::{CoderResult, Decoder, DecoderResult, Encoding};
use std::ffi::c_void;

pub(crate) type Write = unsafe extern "C" fn(*mut c_void, *const u8, usize) -> i32;

#[repr(C)]
pub(crate) struct DecoderHost {
    open: unsafe extern "C" fn(*const u8, usize, u32, Write, *mut c_void) -> *mut c_void,
    decode: unsafe extern "C" fn(*mut c_void, *const u8, usize, u32, Write, *mut c_void) -> i32,
    close: unsafe extern "C" fn(*mut c_void),
}

pub(crate) static HOST: DecoderHost = DecoderHost {
    open,
    decode,
    close,
};

struct State {
    encoding: &'static Encoding,
    fatal: bool,
    ignore_bom: bool,
    decoder: Option<Decoder>,
}

impl State {
    fn new(label: &[u8], flags: u32) -> Option<Self> {
        Some(Self {
            encoding: Encoding::for_label_no_replacement(label)?,
            fatal: flags & 1 != 0,
            ignore_bom: flags & 2 != 0,
            decoder: None,
        })
    }

    fn convert(&mut self, data: &[u8], stream: bool) -> Result<String, i32> {
        // flush 또는 오류 뒤에는 종료한 디코더를 다시 호출하지 않는다.
        let mut decoder = self.decoder.take().unwrap_or_else(|| {
            if self.ignore_bom {
                self.encoding.new_decoder_without_bom_handling()
            } else {
                self.encoding.new_decoder_with_bom_removal()
            }
        });
        let capacity = decoder.max_utf8_buffer_length(data.len()).ok_or(2)?;
        let mut out = String::new();
        out.try_reserve_exact(capacity).map_err(|_| 2)?;
        let consumed = if self.fatal {
            let (result, count) =
                decoder.decode_to_string_without_replacement(data, &mut out, !stream);
            match result {
                DecoderResult::InputEmpty => count,
                DecoderResult::Malformed(..) => return Err(1),
                DecoderResult::OutputFull => return Err(2),
            }
        } else {
            let (result, count, _) = decoder.decode_to_string(data, &mut out, !stream);
            if result != CoderResult::InputEmpty {
                return Err(2);
            }
            count
        };
        if consumed != data.len() {
            return Err(2);
        }
        if stream {
            self.decoder = Some(decoder);
        }
        Ok(out)
    }
}

// 호스트는 입력 포인터를 length 바이트만큼 읽을 수 있게 유지하며 빈 입력에만 NULL을 쓴다.
pub(crate) unsafe fn source<'a>(bytes: *const u8, length: usize) -> Option<&'a [u8]> {
    if length == 0 {
        return Some(&[]);
    }
    if bytes.is_null() || length > isize::MAX as usize {
        return None;
    }
    Some(unsafe { std::slice::from_raw_parts(bytes, length) })
}

unsafe extern "C" fn open(
    label: *const u8,
    length: usize,
    flags: u32,
    write: Write,
    user: *mut c_void,
) -> *mut c_void {
    let Some(state) = unsafe { source(label, length) }.and_then(|s| State::new(s, flags)) else {
        return std::ptr::null_mut();
    };
    let name = state.encoding.name().to_ascii_lowercase();
    if unsafe { write(user, name.as_ptr(), name.len()) } != 0 {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::new(state)).cast()
}

unsafe extern "C" fn decode(
    ptr: *mut c_void,
    input: *const u8,
    length: usize,
    stream: u32,
    write: Write,
    user: *mut c_void,
) -> i32 {
    let Some(bytes) = (unsafe { source(input, length) }) else {
        return 1;
    };
    // 이 상태는 open에서 생성하고 소유 스레드가 단독으로 관리한다.
    let Some(state) = (unsafe { ptr.cast::<State>().as_mut() }) else {
        return 1;
    };
    match state.convert(bytes, stream != 0) {
        Ok(result) => unsafe { write(user, result.as_ptr(), result.len()) },
        Err(status) => status,
    }
}

unsafe extern "C" fn close(ptr: *mut c_void) {
    if !ptr.is_null() {
        // 단일 소유 V8 핸들의 수거 또는 세션 해제 시 한 번만 반환된다.
        drop(unsafe { Box::from_raw(ptr.cast::<State>()) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streaming_errors_reset_bom_and_decoder_state() {
        let mut value = State::new(b"utf-8", 1).unwrap();
        assert_eq!(value.convert(&[0xef, 0xbb], true).unwrap(), "");
        assert_eq!(value.convert(&[0xbf, 0xea], true).unwrap(), "");
        assert_eq!(value.convert(&[0xff], true), Err(1));
        assert_eq!(value.convert(b"\xef\xbb\xbfok", false).unwrap(), "ok");
        assert_eq!(value.convert(&[0xf0], true).unwrap(), "");
        assert_eq!(value.convert(&[], false), Err(1));
        assert_eq!(value.convert(b"", false).unwrap(), "");
    }

    #[test]
    fn replacement_and_legacy_labels_match_their_own_streams() {
        assert!(State::new(b"replacement", 0).is_none());
        assert!(State::new(b"iso-2022-kr", 0).is_none());
        let mut kr = State::new(b" KS_C_5601-1987\t", 0).unwrap();
        assert_eq!(kr.convert(&[0xc7], true).unwrap(), "");
        assert_eq!(kr.convert(&[0xd1, 0xb1, 0xdb], false).unwrap(), "한글");
        let mut keep = State::new(b"utf-8", 2).unwrap();
        assert_eq!(
            keep.convert(b"\xef\xbb\xbf\xe2\x82", false).unwrap(),
            "\u{feff}\u{fffd}"
        );
        assert_eq!(keep.convert(&[0, 65], false).unwrap(), "\0A");
    }
}
