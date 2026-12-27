// S05.2 전용 실행 프로그램이다. 사각형과 확인 신호는 시험 입력이다.
use spinon_core::{EnvironmentRevision, StyleRevision};
use spinon_render::{
    CssRect, CssSize, RuntimeButtonInputError, RuntimeConfirmedFrameRegistry, RuntimePaint,
    RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot, RuntimeSurfaceGeneration,
};
use spinon_runtime::{RuntimeButtonDispatchError, RuntimeSession, TaskPriority};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn generation() -> RuntimeSurfaceGeneration {
    RuntimeSurfaceGeneration::new(1).unwrap()
}

fn run(session: &RuntimeSession, source: &str) {
    let result = session.eval(source, TaskPriority::Background);
    assert_eq!(result.status, 0, "{}", result.report);
    assert!(
        !result.report.contains("timer_failures="),
        "{}",
        result.report
    );
}

fn wait(session: &RuntimeSession, test: &str) {
    let source = format!("if (!({test})) throw Error('wait-s05')");
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        let result = session.eval(&source, TaskPriority::Background);
        assert!(
            !result.report.contains("timer_failures="),
            "{}",
            result.report
        );
        if result.status == 0 {
            return;
        }
        assert!(
            result.status == -4 && result.report.contains("wait-s05") && Instant::now() < end,
            "{}: {}",
            test,
            result.report
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn confirm_button(session: &RuntimeSession, registry: &mut RuntimeConfirmedFrameRegistry) {
    let doc = session.snapshot_document_for_runtime_fixture().unwrap();
    let target = doc.root_children().next().unwrap();
    let key = RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let item = RuntimeRenderBox::new(
        target.id(),
        CssRect::new(0., 0., 10., 10.).unwrap(),
        RuntimePaint::None,
        0,
    );
    let frame = RuntimeRenderSnapshot::new(key, CssSize::new(100., 80.).unwrap(), vec![item])
        .unwrap()
        .with_page_scale_transform(2., 1.5)
        .unwrap();
    let token = registry
        .submit_button(Arc::new(frame), &doc, target, [12., 6.])
        .unwrap();
    if token.frame_id().get() == 1 {
        assert_eq!(
            registry
                .select_button(generation(), [27., 21.])
                .unwrap_err(),
            RuntimeButtonInputError::NoPresentedFrame
        );
    }
    registry.confirm_presented(&token).unwrap();
    println!(
        "fixture_frame={} document={} render={} target={}",
        token.frame_id().get(),
        key.document_revision().get(),
        key.render_tree_revision().get(),
        target.id().get()
    );
}

pub(super) fn run_example() {
    let code =
        std::fs::read_to_string(std::env::args().nth(1).expect("renderer 번들 경로")).unwrap();
    let (session, _) = RuntimeSession::new().unwrap();
    let mut registry = session.create_button_registry(generation(), 2).unwrap();
    run(&session, &code);
    run(&session, "example.counter()");
    wait(
        &session,
        "example.inspect().commits === 1 && document.documentElement.textContent === '0'",
    );
    confirm_button(&session, &mut registry);
    assert_eq!(
        registry
            .select_button(generation(), [150., 60.])
            .unwrap_err(),
        RuntimeButtonInputError::HitMiss
    );
    let click = |registry: &mut RuntimeConfirmedFrameRegistry| {
        registry.select_button(generation(), [27., 21.]).unwrap()
    };
    let deliver = |input| {
        let rx = session.try_dispatch_button(input).unwrap();
        let reply = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        println!(
            "input={} frame={} result={:?}",
            reply.sequence,
            reply.frame_id.get(),
            reply.result
        );
        reply.result
    };
    deliver(click(&mut registry)).unwrap();
    wait(
        &session,
        "example.inspect().commits === 2 && document.documentElement.textContent === '1'",
    );
    println!("counter=0,1");
    let stale = click(&mut registry);
    run(&session, "example.show('old')");
    wait(&session, "example.inspect().commits === 3");
    let detached = Err(RuntimeButtonDispatchError::Target(
        RuntimeButtonInputError::TargetDetached,
    ));
    assert_eq!(deliver(stale), detached);
    confirm_button(&session, &mut registry);
    let queued = click(&mut registry);
    run(&session, "example.show('latest')");
    wait(&session, "example.inspect().commits === 4");
    deliver(queued).unwrap();
    run(&session, "example.show('throw')");
    wait(&session, "example.inspect().commits === 5");
    assert!(
        matches!(deliver(click(&mut registry)),Err(RuntimeButtonDispatchError::JavaScript(message)) if message.contains("example-callback"))
    );
    run(&session, "example.show('recovered')");
    wait(&session, "example.inspect().commits === 6");
    deliver(click(&mut registry)).unwrap();
    run(&session, "example.unmount()");
    wait(
        &session,
        "example.inspect().commits === 7 && document.documentElement === null",
    );
    assert_eq!(deliver(click(&mut registry)), detached);
    run(
        &session,
        "if (example.callbacks.join() !== 'latest,throw,recovered') throw Error(example.callbacks)",
    );
    println!("handlers=latest,throw,recovered root=empty");
}
