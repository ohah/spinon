use super::*;
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "spinon-settings-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap().replace(':', "_")
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn store(&self) -> Store {
        Store::new(&self.0, "demo").unwrap()
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn call(store: &Store, op: &str, user: &str, key: &str, value: &str) -> Outcome {
    store.execute(&serde_json::to_vec(&[op, user, key, value]).unwrap())
}

#[test]
fn ordered_updates_survive_reopen_and_clear_only_one_user() {
    let dir = Dir::new();
    let store = dir.store();
    let get = || call(&dir.store(), "get", "A", "../key", "").unwrap();
    assert_eq!(get(), None);
    call(&store, "set", "A", "../key", "").unwrap();
    assert_eq!(get().as_deref(), Some(""));
    call(&store, "set", "A", "../key", "설정🍀").unwrap();
    call(&store, "set", "B", "../key", "B").unwrap();
    assert_eq!(get().as_deref(), Some("설정🍀"));
    assert_eq!(
        call(
            &Store::new(&dir.0, "other").unwrap(),
            "get",
            "A",
            "../key",
            ""
        ),
        Ok(None)
    );
    call(&store, "remove", "A", "absent", "").unwrap();
    call(&store, "clear", "B", "", "").unwrap();
    assert_eq!(call(&store, "get", "B", "../key", ""), Ok(None));
    assert_eq!(get().as_deref(), Some("설정🍀"));
    call(&store, "remove", "A", "../key", "").unwrap();
    assert_eq!(get(), None);
}

#[test]
fn quota_accounts_for_replaced_values_and_utf8() {
    let dir = Dir::new();
    let store = dir.store();
    let put = |v: &str| call(&store, "set", "u", "a", v);
    let max = "🌿".repeat(16384);
    put(&max).unwrap();
    assert_eq!(put(&(max.clone() + "x")), Err("QuotaExceededError"));
    assert_eq!(call(&store, "get", "u", "a", "").unwrap().unwrap(), max);
    let rows: Vec<_> = (0..256)
        .map(|i| ("u".into(), i.to_string(), String::new()))
        .collect();
    store.save(&rows).unwrap();
    assert_eq!(put("new"), Err("QuotaExceededError"));
    call(&store, "set", "u", "0", "ok").unwrap();
    let rows: Vec<_> = (0..16)
        .map(|i| ("u".into(), format!("k{i:02}"), "x".repeat(65532)))
        .collect();
    store.save(&rows).unwrap();
    assert_eq!(put(""), Err("QuotaExceededError"));
    call(&store, "remove", "u", "k00", "").unwrap();
    put("ok").unwrap();
}

#[test]
fn rejected_paths_corrupt_files_and_failed_renames_never_replace_the_original() {
    let dir = Dir::new();
    for bad in ["", "A", "../escape", "a.b", "a/b", "한글", &"a".repeat(65)] {
        assert!(Store::new(&dir.0, bad).is_none());
    }
    let store = dir.store();
    let put = || call(&store, "set", "u", "k", "new");
    assert_eq!(store.execute(b"{}"), Err("TypeError"));
    assert_eq!(call(&store, "set", "", "k", ""), Err("TypeError"));
    for broken in [r#"["#, r#"[2,[]]"#, r#"[1,[["a","b",""],["a","b","v"]]]"#] {
        fs::write(&store.path, broken).unwrap();
        assert_eq!(put(), Err("DataError"));
        assert_eq!(fs::read_to_string(&store.path).unwrap(), broken);
    }
    store
        .save(&[("u".into(), "k".into(), "old".into())])
        .unwrap();
    let guard = open_file(&store.path.with_extension("lock"), false).unwrap();
    guard.try_lock().unwrap();
    assert_eq!(put(), Err("InvalidStateError"));
    drop(guard);
    let tmp = store.path.with_extension("new");
    fs::create_dir(&tmp).unwrap();
    assert_eq!(put(), Err("UnknownError"));
    fs::remove_dir(&tmp).unwrap();
    fs::write(&tmp, "interrupted").unwrap();
    assert_eq!(
        call(&store, "get", "u", "k", "").unwrap().as_deref(),
        Some("old")
    );
    put().unwrap();
    assert_eq!(
        call(&store, "get", "u", "k", "").unwrap().as_deref(),
        Some("new")
    );
    assert!(!tmp.exists());
}
