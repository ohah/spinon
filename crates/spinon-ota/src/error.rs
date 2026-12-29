//! 설치기와 발행 도구에서 사용하는 실패 원인과 파일 오류 변환.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    #[cfg(feature = "local-publisher")]
    Size,
    Busy,
    Format,
    Signature,
    Replay,
    Incompatible,
    Integrity,
    Expired,
    InsufficientSpace,
    State,
    Stale,
    BuiltinFailed,
    Io(std::io::ErrorKind),
    Graph(spinon_graph::Error),
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => {
                Self::InsufficientSpace
            }
            kind => Self::Io(kind),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
