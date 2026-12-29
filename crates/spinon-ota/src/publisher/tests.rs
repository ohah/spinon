use super::*;

#[test]
fn save_requires_the_same_catalog_and_marker_seen_at_open() {
    let root = std::env::temp_dir().join(format!("spinon-catalog-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let config = Config {
        root: root.clone(),
        builtin: root.join("unused"),
        host: spinon_graph::Host {
            application_id: "app".into(),
            platform: "ios".into(),
            architecture: "arm64".into(),
            runtime_id: "r1".into(),
        },
        channel: "stable".into(),
        key_id: "local".into(),
        feature: "main".into(),
        data_version: "db1".into(),
        public_key: [0; 32],
        timeout: std::time::Duration::from_secs(10),
    };
    let registry = root.join("publisher-v1");
    let file = registry.join("channels.json");
    let marker = registry.join("initialized");
    let initial = Catalog::open(&config).unwrap();
    fs::write(&file, b"later").unwrap();
    assert_eq!(initial.save(), Err(Error::State));
    assert_eq!(fs::read(&file).unwrap(), b"later");
    assert!(!marker.exists());
    fs::remove_file(&file).unwrap();

    Catalog::open(&config).unwrap().save().unwrap();
    let current = fs::read(&file).unwrap();
    let stale = Catalog::open(&config).unwrap();
    let mut replacement = current.clone();
    replacement.push(b' ');
    fs::write(&file, &replacement).unwrap();
    assert_eq!(stale.save(), Err(Error::State));
    assert_eq!(fs::read(&file).unwrap(), replacement);
    assert!(!registry.join(".pending").exists());

    let stale = Catalog::open(&config).unwrap();
    fs::remove_file(&marker).unwrap();
    assert_eq!(stale.save(), Err(Error::State));
    assert!(matches!(Catalog::open(&config), Err(Error::State)));
    assert_eq!(fs::read(&file).unwrap(), replacement);
    assert!(!marker.exists());
    fs::remove_dir_all(root).unwrap();
}
