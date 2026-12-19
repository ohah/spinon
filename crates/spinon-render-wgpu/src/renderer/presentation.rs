pub(super) struct SubmittedSurfaceFrame {
    pub(super) submission: wgpu::SubmissionIndex,
    pub(super) current_after_submit: bool,
    pub(super) present_gate_accepted: bool,
    pub(super) did_present: bool,
}

pub(super) fn submit_and_present_frame<Frame>(
    queue: &wgpu::Queue,
    command_buffer: wgpu::CommandBuffer,
    frame: Frame,
    is_current: &impl Fn() -> bool,
    present_if_current: impl FnOnce(&mut dyn FnMut()) -> bool,
    mut present_frame: impl FnMut(Frame),
    after_submit: impl FnOnce(),
) -> SubmittedSurfaceFrame {
    let submission = queue.submit([command_buffer]);
    after_submit();

    let current_after_submit = is_current();
    if !current_after_submit {
        return SubmittedSurfaceFrame {
            submission,
            current_after_submit,
            present_gate_accepted: false,
            did_present: false,
        };
    }

    let mut frame = Some(frame);
    let mut did_present = false;
    let mut present = || {
        if let Some(frame) = frame.take() {
            present_frame(frame);
            did_present = true;
        }
    };
    let present_gate_accepted = present_if_current(&mut present);

    SubmittedSurfaceFrame {
        submission,
        current_after_submit,
        present_gate_accepted,
        did_present,
    }
}
