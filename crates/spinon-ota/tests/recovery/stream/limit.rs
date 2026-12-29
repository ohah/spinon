use super::*;

// 예산 안의 마지막 바이트에서 EOF를 확인할 때만 한 바이트를 더 허용한다.
struct Meter<'a> {
    data: &'a [u8],
    remaining: usize,
    step: usize,
}

impl Read for Meter<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        assert!(buf.len() <= self.remaining);
        let len = self.step.min(buf.len());
        let n = self.data.read(&mut buf[..len])?;
        self.remaining -= n;
        Ok(n)
    }
}

#[test]
fn wire_limit_stops_at_one_excess_byte_and_preserves_the_candidate() {
    let app = App::new();
    let shared = b".shared {color:red}";
    attach(&app, &app.dir.join("A"), shared);
    let dir = app.release("B", "A", 1);
    attach(&app, &dir, shared);
    let css = (0..500)
        .map(|i| format!(".a{i} {{color:blue}}\n"))
        .collect::<String>();
    attach(&app, &dir, css.as_bytes());
    let (bytes, report) = bundle(&app, "A", &dir);
    assert_eq!((report.reused_objects, report.gzip_objects), (1, 1));
    let size = bytes.len();
    let signature = 8 + fs::metadata(dir.join("release.json")).unwrap().len() as usize;
    let header = offset(&dir);
    let compressed = header + 5 + b"globalThis.boot='B'".len();
    assert_eq!(bytes[compressed], 1);
    let mut recovery = app.open();
    let root = app.config().root;
    let state = root.join("state.json");
    let old = fs::read(&state).unwrap();
    for limit in [
        1,
        5,
        signature,
        signature + 63,
        header - 1,
        header,
        header + 3,
        compressed - 1,
        compressed + 2,
        compressed + 5,
        size - 1,
    ] {
        recovery.set_wire_limit(limit as u64).unwrap();
        for invalid in [0, MAX_WIRE + 1, u64::MAX] {
            assert_eq!(recovery.set_wire_limit(invalid), Err(Error::Size));
        }
        for step in [1, 8192] {
            let mut input = Meter {
                data: &bytes,
                remaining: limit + 1,
                step,
            };
            assert_eq!(
                recovery.install_stream(&mut input, TIME, || Ok(10)),
                Err(Error::Size)
            );
            assert_eq!(input.remaining, 0);
            assert_eq!(recovery.high_water(), 0);
            assert_eq!(fs::read(&state).unwrap(), old);
            for path in ["objects", "graphs"] {
                assert_eq!(fs::read_dir(root.join(path)).unwrap().count(), 0);
            }
        }
    }
    recovery.set_wire_limit(size as u64).unwrap();
    let mut extra = bytes.clone();
    extra.extend_from_slice(&[1, 2]);
    let mut input = extra.as_slice();
    assert_eq!(
        recovery.install_stream(&mut input, TIME, || Ok(10)),
        Err(Error::Size)
    );
    assert_eq!(input, &[2]);
    assert_eq!(fs::read(&state).unwrap(), old);
    let mut exact = Meter {
        data: &bytes,
        remaining: size + 1,
        step: 1,
    };
    assert_eq!(
        recovery
            .install_stream(&mut exact, TIME, || Ok(10))
            .unwrap(),
        report
    );
    assert_eq!(exact.remaining, 1);
    assert_eq!(recovery.begin(11).unwrap().snapshot.id(), "B");
    drop(recovery);
    let mut reopened = app.open();
    assert_eq!(reopened.begin(12).unwrap().snapshot.id(), "A");
    assert_eq!(reopened.high_water(), 1);
}

#[test]
fn wire_limit_is_per_handle_and_independent_of_directory_installs() {
    let app = App::new();
    let dir = app.release("B", "A", 1);
    let (bytes, report) = bundle(&app, "A", &dir);
    let mut recovery = app.open();
    recovery.set_wire_limit(1).unwrap();
    drop(recovery);
    assert_eq!(
        app.open()
            .install_stream(&bytes[..], TIME, || Ok(10))
            .unwrap(),
        report
    );
    let other = App::new();
    let mut recovery = other.open();
    recovery.set_wire_limit(1).unwrap();
    recovery.install(&other.release("B", "A", 1), 10).unwrap();
}
