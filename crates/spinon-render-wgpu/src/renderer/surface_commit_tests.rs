use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use super::presentation::submit_and_present_frame;

fn device_and_queue() -> (wgpu::Instance, wgpu::Device, wgpu::Queue) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::METAL | wgpu::Backends::VULKAN | wgpu::Backends::GL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        ..Default::default()
    }))
    .expect("test GPU adapter is available");
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: adapter.limits(),
        ..Default::default()
    }))
    .expect("test GPU device can be created");
    (instance, device, queue)
}

fn empty_command_buffer(device: &wgpu::Device) -> wgpu::CommandBuffer {
    device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("spinon-surface-commit-test-encoder"),
        })
        .finish()
}

#[test]
fn submit_then_invalidation_prevents_entering_the_present_gate() {
    let (_instance, device, queue) = device_and_queue();
    let sequence = Arc::new(AtomicU64::new(7));
    let (submitted_tx, submitted_rx) = mpsc::channel();
    let (invalidated_tx, invalidated_rx) = mpsc::channel();
    let invalidator = {
        let sequence = Arc::clone(&sequence);
        thread::spawn(move || {
            submitted_rx
                .recv_timeout(Duration::from_secs(2))
                .expect("WGPU command buffer must be submitted before invalidation");
            sequence.store(8, Ordering::Release);
            invalidated_tx.send(()).unwrap();
        })
    };

    let present_gate_calls = AtomicUsize::new(0);
    let present_calls = AtomicUsize::new(0);
    let result = submit_and_present_frame(
        &queue,
        empty_command_buffer(&device),
        (),
        &|| sequence.load(Ordering::Acquire) == 7,
        |present| {
            present_gate_calls.fetch_add(1, Ordering::Relaxed);
            if sequence.load(Ordering::Acquire) == 7 {
                present();
                true
            } else {
                false
            }
        },
        |_| {
            present_calls.fetch_add(1, Ordering::Relaxed);
        },
        || {
            submitted_tx.send(()).unwrap();
            invalidated_rx
                .recv_timeout(Duration::from_secs(2))
                .expect("invalidation must finish in the post-submit window");
        },
    );

    invalidator.join().unwrap();
    assert!(!result.current_after_submit);
    assert!(!result.present_gate_accepted);
    assert!(!result.did_present);
    assert_eq!(present_gate_calls.load(Ordering::Relaxed), 0);
    assert_eq!(present_calls.load(Ordering::Relaxed), 0);
    assert_eq!(sequence.load(Ordering::Acquire), 8);
}

#[test]
fn invalidation_winning_after_the_post_submit_check_prevents_stale_present() {
    let (_instance, device, queue) = device_and_queue();
    let sequence = Arc::new(AtomicU64::new(11));
    let (gate_entered_tx, gate_entered_rx) = mpsc::channel();
    let (invalidated_tx, invalidated_rx) = mpsc::channel();
    let invalidator = {
        let sequence = Arc::clone(&sequence);
        thread::spawn(move || {
            gate_entered_rx
                .recv_timeout(Duration::from_secs(2))
                .expect("post-submit sequence check must pass before gate entry");
            sequence.store(12, Ordering::Release);
            invalidated_tx.send(()).unwrap();
        })
    };

    let present_calls = AtomicUsize::new(0);
    let result = submit_and_present_frame(
        &queue,
        empty_command_buffer(&device),
        (),
        &|| sequence.load(Ordering::Acquire) == 11,
        |present| {
            gate_entered_tx.send(()).unwrap();
            invalidated_rx
                .recv_timeout(Duration::from_secs(2))
                .expect("invalidation must win before the final gate check");
            if sequence.load(Ordering::Acquire) == 11 {
                present();
                true
            } else {
                false
            }
        },
        |_| {
            present_calls.fetch_add(1, Ordering::Relaxed);
        },
        || {},
    );

    invalidator.join().unwrap();
    assert!(result.current_after_submit);
    assert!(!result.present_gate_accepted);
    assert!(!result.did_present);
    assert_eq!(present_calls.load(Ordering::Relaxed), 0);
    assert_eq!(sequence.load(Ordering::Acquire), 12);
}

#[test]
fn current_submitted_frame_is_presented_once_through_the_commit_gate() {
    let (_instance, device, queue) = device_and_queue();
    let sequence = AtomicU64::new(15);
    let gate_calls = AtomicUsize::new(0);
    let present_calls = AtomicUsize::new(0);
    let result = submit_and_present_frame(
        &queue,
        empty_command_buffer(&device),
        (),
        &|| sequence.load(Ordering::Acquire) == 15,
        |present| {
            gate_calls.fetch_add(1, Ordering::Relaxed);
            if sequence.load(Ordering::Acquire) == 15 {
                present();
                true
            } else {
                false
            }
        },
        |_| {
            present_calls.fetch_add(1, Ordering::Relaxed);
        },
        || {},
    );

    assert!(result.current_after_submit);
    assert!(result.present_gate_accepted);
    assert!(result.did_present);
    assert_eq!(gate_calls.load(Ordering::Relaxed), 1);
    assert_eq!(present_calls.load(Ordering::Relaxed), 1);
}

#[test]
fn gate_result_must_match_whether_the_present_callback_ran() {
    let (_instance, device, queue) = device_and_queue();
    let sequence = AtomicU64::new(21);
    let current_without_present = submit_and_present_frame(
        &queue,
        empty_command_buffer(&device),
        (),
        &|| sequence.load(Ordering::Acquire) == 21,
        |_| true,
        |_| {},
        || {},
    );
    assert_ne!(
        current_without_present.present_gate_accepted,
        current_without_present.did_present
    );
    assert!(current_without_present.present_gate_accepted);
    assert!(!current_without_present.did_present);

    let present_calls = AtomicUsize::new(0);
    let rejected_after_present = submit_and_present_frame(
        &queue,
        empty_command_buffer(&device),
        (),
        &|| sequence.load(Ordering::Acquire) == 21,
        |present| {
            present();
            false
        },
        |_| {
            present_calls.fetch_add(1, Ordering::Relaxed);
        },
        || {},
    );
    assert_ne!(
        rejected_after_present.present_gate_accepted,
        rejected_after_present.did_present
    );
    assert!(!rejected_after_present.present_gate_accepted);
    assert!(rejected_after_present.did_present);
    assert_eq!(present_calls.load(Ordering::Relaxed), 1);
}
