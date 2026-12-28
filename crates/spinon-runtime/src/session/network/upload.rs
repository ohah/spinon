use super::transport::BODY_LIMIT;
use bytes::Bytes;
use http_body::{Body, Frame};
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use tokio::sync::mpsc;

pub(super) struct Upload {
    channel: mpsc::Sender<Option<Bytes>>,
    ready: bool,
    remaining: usize,
    chunks: usize,
}

pub(super) struct Source {
    channel: mpsc::Receiver<Option<Bytes>>,
    notify: Box<dyn Fn() -> bool + Send + Sync>,
    waiting: bool,
    ended: Arc<AtomicBool>,
}

impl Upload {
    pub(super) fn pair(notify: impl Fn() -> bool + Send + Sync + 'static) -> (Self, Source) {
        let (tx, rx) = mpsc::channel(1);
        let upload = Self {
            channel: tx,
            ready: false,
            remaining: BODY_LIMIT,
            chunks: 4096,
        };
        let source = Source {
            channel: rx,
            notify: Box::new(notify),
            waiting: false,
            ended: Arc::default(),
        };
        (upload, source)
    }

    pub(super) fn request(&mut self) -> bool {
        !std::mem::replace(&mut self.ready, true)
    }

    // V8 소유 스레드에서는 전송 작업자를 기다리지 않는다.
    pub(super) fn supply(&mut self, end: bool, data: &[u8]) -> bool {
        if !self.ready || (end && !data.is_empty()) {
            return false;
        }
        let message = if end {
            None
        } else {
            if data.len() > self.remaining || self.chunks == 0 {
                return false;
            }
            self.remaining -= data.len();
            self.chunks -= 1;
            Some(Bytes::copy_from_slice(data))
        };
        self.ready = false;
        self.channel.try_send(message).is_ok()
    }
}

impl Source {
    pub(super) fn completion(&self) -> Arc<AtomicBool> {
        self.ended.clone()
    }
}

impl Body for Source {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, io::Error>>> {
        if self.is_end_stream() {
            return Poll::Ready(None);
        }
        if !self.waiting {
            if !(self.notify)() {
                return Poll::Ready(Some(Err(io::ErrorKind::Interrupted.into())));
            }
            self.waiting = true;
        }
        let message = std::task::ready!(self.channel.poll_recv(cx));
        self.waiting = false;
        match message {
            Some(Some(data)) => Poll::Ready(Some(Ok(Frame::data(data)))),
            Some(None) => {
                self.ended.store(true, Ordering::Release);
                Poll::Ready(None)
            }
            // 취소로 송신자가 사라진 경우를 정상 종료로 처리하지 않는다.
            None => Poll::Ready(Some(Err(io::ErrorKind::UnexpectedEof.into()))),
        }
    }

    fn is_end_stream(&self) -> bool {
        self.ended.load(Ordering::Acquire)
    }
}
