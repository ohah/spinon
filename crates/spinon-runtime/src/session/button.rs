use std::num::NonZeroU64;
use std::sync::{Mutex, mpsc};

use spinon_render::{
    RuntimeButtonClick, RuntimeButtonInputError, RuntimeButtonSession, RuntimeConfirmedFrameError,
    RuntimeConfirmedFrameRegistry, RuntimeFrameId, RuntimeSurfaceGeneration,
};

use super::actor::{
    CallbackState, begin_execution, finish_execution, publish_document_change, v8_error,
};
use super::ua_cascade::RuntimeUaCascadeHandle;
use super::{ERR_CLOSED, EnqueueError, RuntimeControl, RuntimeSession, SpinonV8Runtime, lock};
use crate::v8::{spinon_v8_runtime_dispatch, spinon_v8_runtime_was_terminated};

pub(super) struct ButtonRoute {
    session: RuntimeButtonSession,
    last_sequence: u64,
}

/// 등록부 생성과 클릭 접수의 즉시 거부 사유다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeButtonAdmissionError {
    Frame(RuntimeConfirmedFrameError),
    AlreadyBound,
    StaleRuntimeGeneration,
    InputOutOfOrder,
    QueueFull,
    SessionClosing,
}

/// 접수 뒤 소유 스레드가 확인한 오류다.
#[derive(Debug, Eq, PartialEq)]
pub enum RuntimeButtonDispatchError {
    Target(RuntimeButtonInputError),
    SessionClosing,
    Worker,
    Cancelled,
    JavaScript(String),
}

/// 좌표와 앱 데이터는 보존하지 않는다. 성공은 V8 dispatch 반환을 의미한다.
#[derive(Debug, Eq, PartialEq)]
pub struct RuntimeButtonReply {
    pub sequence: NonZeroU64,
    pub frame_id: RuntimeFrameId,
    pub result: Result<(), RuntimeButtonDispatchError>,
}

pub(super) struct QueuedButton {
    click: RuntimeButtonClick,
    session: RuntimeButtonSession,
    reply: mpsc::SyncSender<RuntimeButtonReply>,
}

impl RuntimeSession {
    /// 초기화 시 한 번만 등록부를 만든다. 표면 교체는 같은 등록부에서 처리한다.
    pub fn create_button_registry(
        &self,
        generation: RuntimeSurfaceGeneration,
        capacity: usize,
    ) -> Result<RuntimeConfirmedFrameRegistry, RuntimeButtonAdmissionError> {
        use RuntimeButtonAdmissionError as Error;
        let mut control = lock(&self.control);
        if control.closing {
            return Err(Error::SessionClosing);
        }
        if control.button_route.is_some() {
            return Err(Error::AlreadyBound);
        }
        let registry =
            RuntimeConfirmedFrameRegistry::new(generation, capacity).map_err(Error::Frame)?;
        control.button_route = Some(ButtonRoute {
            session: registry.button_session(),
            last_sequence: 0,
        });
        Ok(registry)
    }

    /// UI에서 잠금·대기열 공간·JS 완료를 기다리지 않는다. 응답은 별도로 회수한다.
    pub fn try_dispatch_button(
        &self,
        click: RuntimeButtonClick,
    ) -> Result<mpsc::Receiver<RuntimeButtonReply>, RuntimeButtonAdmissionError> {
        use RuntimeButtonAdmissionError as Error;
        let _submission = self.submission.try_lock().map_err(|_| Error::QueueFull)?;
        let mut control = self.control.try_lock().map_err(|_| Error::QueueFull)?;
        if control.closing {
            return Err(Error::SessionClosing);
        }
        let route = control
            .button_route
            .as_mut()
            .ok_or(Error::StaleRuntimeGeneration)?;
        if !click.belongs_to(&route.session) {
            return Err(Error::StaleRuntimeGeneration);
        }
        let sequence = click.sequence().get();
        if sequence <= route.last_sequence {
            return Err(Error::InputOutOfOrder);
        }
        let (reply, receiver) = mpsc::sync_channel(1);
        self.scheduler
            .enqueue_button(Box::new(QueuedButton {
                click,
                session: route.session.clone(),
                reply,
            }))
            .map_err(|reason| match reason {
                EnqueueError::Stopped => Error::SessionClosing,
                EnqueueError::Full => Error::QueueFull,
            })?;
        route.last_sequence = sequence;
        Ok(receiver)
    }
}

impl QueuedButton {
    fn response(&self, result: Result<(), RuntimeButtonDispatchError>) -> RuntimeButtonReply {
        RuntimeButtonReply {
            sequence: self.click.sequence(),
            frame_id: self.click.token().frame_id(),
            result,
        }
    }

    pub(super) fn reject(self, error: RuntimeButtonDispatchError) {
        let _ = self.reply.try_send(self.response(Err(error)));
    }

    pub(super) fn dispatch(
        self,
        control: &Mutex<RuntimeControl>,
        runtime: *mut SpinonV8Runtime,
        callbacks: &mut CallbackState,
        cascade: &RuntimeUaCascadeHandle,
    ) {
        use RuntimeButtonDispatchError as Error;
        let generation = match begin_execution(control, runtime) {
            Ok(value) => value,
            Err(response) => {
                self.reject(if response.status == ERR_CLOSED {
                    Error::SessionClosing
                } else {
                    Error::Worker
                });
                return;
            }
        };
        let mut response = self.response(Ok(()));
        let target = callbacks
            .document
            .button_external_id(self.click, &self.session);
        let status = target.map(|node| {
            callbacks.reset_operation();
            let before = callbacks.document.document_revision();
            let result = unsafe { spinon_v8_runtime_dispatch(runtime, node) };
            publish_document_change(callbacks, cascade, before);
            let terminated = unsafe { spinon_v8_runtime_was_terminated(runtime) != 0 };
            (result, terminated)
        });
        let cancelled = finish_execution(control, runtime, generation);
        response.result = match status {
            Err(reason) => Err(Error::Target(reason)),
            Ok((0, _)) => Ok(()),
            Ok((_, true)) if cancelled => Err(Error::Cancelled),
            Ok(_) => Err(Error::JavaScript(v8_error(runtime))),
        };
        let _ = self.reply.try_send(response);
    }
}
