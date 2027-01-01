use super::*;
fn sandbox() -> (tempfile::TempDir, Store) {
    let temp = tempfile::tempdir().unwrap();
    let store = Store {
        user: temp.path().join("Test User 示例"),
        root: temp.path().join("Assistant 测试"),
    };
    fs::create_dir_all(&store.user).unwrap();
    fs::create_dir_all(&store.root).unwrap();
    (temp, store)
}
#[test]
fn percentage_endpoints_are_exact() {
    for i in 0..=10000 {
        let f = i as f64 / 10000.;
        let parsed =
            rows(&json!({"groups":[{"buckets":[{"id":"gemini-5h","remaining_fraction":f}]}]}))
                .unwrap();
        let val = text(&parsed[0]["remaining"]);
        assert_eq!(val == "0%", i == 0, "at {f}");
        assert_eq!(val == "100%", i == 10000, "at {f}");
    }
}
#[test]
fn ignore_malformed_and_negative_limits() {
    let r=rows(&json!({"groups":[null,{},{"buckets":[null,{"id":" ","remaining_amount":0},{"id":"bad","remaining_amount":-3},{"id":"foo","remaining_fraction":null},{"id":"good","remaining_amount":0.0},{"id":"good","remaining_amount":42}]}]})).unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0]["remaining"], "0");
}
#[test]
fn ignore_unrelated_profile_artifacts() {
    let (_t, s) = sandbox();
    let id = s.add().unwrap();
    fs::write(
        s.root
            .join("profiles")
            .join(format!("{}.tmp", Id::new_v4())),
        b"x",
    )
    .unwrap();
    let dir = s.root.join("identities");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{}.bak", Id::new_v4())), b"x").unwrap();
    fs::create_dir(dir.join(format!("{}.json", Id::new_v4()))).unwrap();
    assert_eq!(s.accounts(), vec![id]);
}
#[test]
fn multiple_accounts_deduplicate_and_preserve_selection() -> Result<()> {
    let (_t, s) = sandbox();
    let mut ids = vec![];
    for i in 0..32 {
        let a = s.add()?;
        ids.push(a);
        save(
            s.file("identities", a),
            &json!({"email":format!("user{i}@example.org")}),
        )?;
    }
    let a = ids[19];
    save(s.root.join("selected.json"), &json!(a.to_string()))?;
    ids.sort();
    assert_eq!(s.accounts(), ids);
    assert_eq!(s.active(), Some(a));
    let guard = s.lock("switch-account.lock")?;
    assert!(s.switch(ids[0]).is_err());
    assert_eq!(s.active(), Some(a));
    drop(guard);
    s.switch(ids[0])?;
    assert_eq!(s.active(), Some(ids[0]));
    Ok(())
}
#[test]
fn malformed_settings_and_failed_writes_preserve_existing_files() -> Result<()> {
    let (_t, s) = sandbox();
    let a = s.add()?;
    let p = s.home(a).join(CLI).join("settings.json");
    save(&p, &json!({"theme":"test"}))?;
    let shared = s.user.join(CLI).join("settings.json");
    fs::create_dir_all(shared.parent().unwrap())?;
    fs::write(&shared, b"{")?;
    assert!(s.prepare(a).is_err());
    assert_eq!(read(&p)["theme"], "test");
    assert!(save(p.join("child"), &json!(false)).is_err());
    assert_eq!(read(&p)["theme"], "test");
    Ok(())
}
#[test]
fn snapshots_never_replace_existing_files() -> Result<()> {
    let (t, _) = sandbox();
    let src = t.path().join("a.db");
    let dest = t.path().join("b.db");
    Connection::open(&src)?.execute_batch("CREATE TABLE data(k)")?;
    fs::write(&dest, b"keep")?;
    assert!(snapshot(&src, &dest).is_err());
    assert_eq!(fs::read(dest)?, b"keep");
    Ok(())
}

#[test]
fn offline_cli_refresh_and_failures() -> Result<()> {
    const CHILD: &str = "AGYDESK_TEST_CHILD";
    if env::var_os(CHILD).is_none() {
        let tmp = tempfile::tempdir()?;
        let exe = tmp
            .path()
            .join(if cfg!(windows) { "agy.exe" } else { "agy" });
        let status = Command::new("rustc")
            .args(["--edition=2021", "tests/fixtures/fake_agy.rs", "-o"])
            .arg(&exe)
            .status()?;
        ensure!(status.success(), "cannot build mock CLI");
        let path = env::join_paths(
            std::iter::once(tmp.path().to_owned())
                .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default())),
        )?;
        let output = Command::new(env::current_exe()?)
            .env("PATH", path)
            .env(CHILD, &exe)
            .args([
                "--exact",
                "core::boundaries::offline_cli_refresh_and_failures",
                "--nocapture",
            ])
            .output()?;
        ensure!(
            output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        return Ok(());
    }
    let fake = PathBuf::from(env::var_os(CHILD).unwrap());
    ensure!(
        fake.is_file()
            && env::split_paths(&env::var_os("PATH").unwrap())
                .next()
                .as_deref()
                == fake.parent(),
        "invalid fixture"
    );
    let (_t, s) = sandbox();
    let a = s.add()?;
    let scenario = s.home(a).join("scenario");
    let cache = s.file("usage", a);
    fs::write(&scenario, "ok")?;
    s.refresh(a, true)?;
    let good = read(&cache);
    assert_eq!(good["rows"][0]["remaining"], "50%");
    assert_eq!(good["rows"].as_array().unwrap().len(), 1);
    assert_eq!(good["plan"], "Google AI Plus");
    for case in ["broken", "empty", "error", "signed-out", "large", "invalid"] {
        fs::write(&scenario, case)?;
        assert!(s.refresh(a, false).is_err(), "{case}");
        assert_eq!(read(&cache), good, "{case}");
    }
    let guard = s.lock(&format!("refresh-{a}.lock"))?;
    fs::write(&scenario, "ok")?;
    assert!(s.refresh(a, false).is_err());
    drop(guard);
    fs::write(&scenario, "blank-plan")?;
    s.refresh(a, false)?;
    assert_eq!(read(&cache)["plan"], good["plan"]);
    fs::write(&scenario, "slow")?;
    let start = Instant::now();
    assert_eq!(
        s.query(a, &["usage", "--json"], 1).unwrap_err().to_string(),
        "timeout"
    );
    assert!(start.elapsed() < Duration::from_secs(6));
    fs::write(&scenario, "other")?;
    assert!(s.refresh(a, false).is_err());
    assert!(!cache.exists());
    fs::write(&scenario, "fixture-db")?;
    save(s.root.join("selected.json"), &json!(a.to_string()))?;
    Connection::open(s.home(a).join("empty-fixture.db"))?
        .execute_batch("CREATE TABLE sample(n);INSERT INTO sample VALUES(7);")?;
    let folder = s
        .root
        .join("backups")
        .join(a.to_string())
        .join("11111111-1111-4111-8111-111111111111");
    fs::create_dir_all(&folder)?;
    for name in ["9.db", "10.db", "readme.txt", "manual.db"] {
        fs::write(folder.join(name), b"fixture")?;
    }
    for n in 1..=5 {
        Connection::open(s.home(a).join("empty-fixture.db"))?
            .execute("UPDATE sample SET n=?1", [n])?;
        assert_eq!(s.terminal(&["-c".into()])?, 0);
    }
    assert!(folder.join("manual.db").exists() && folder.join("readme.txt").exists());
    assert!(!folder.join("9.db").exists());
    let files: Vec<_> = fs::read_dir(&folder)?
        .flatten()
        .filter(|f| f.file_name().to_string_lossy().len() > 10)
        .collect();
    assert_eq!(files.len(), 3);
    let mut values = vec![];
    for file in &files {
        let db = Connection::open(file.path())?;
        values.push(db.query_row("SELECT n FROM sample", [], |r| r.get::<_, i32>(0))?);
    }
    values.sort();
    assert_eq!(values, [3, 4, 5]);
    fs::write(&scenario, "unchanged")?;
    assert_eq!(s.terminal(&["-c".into()])?, 0);
    assert!(files.iter().all(|entry| entry.path().exists()));
    Ok(())
}

#[test]
fn wal_only_commits_change_the_stamp() -> Result<()> {
    let (dir, _) = sandbox();
    let path = dir.path().join("sample.db");
    let db = Connection::open(&path)?;
    db.execute_batch(
        "PRAGMA journal_mode=WAL;PRAGMA wal_autocheckpoint=0;CREATE TABLE sample(n);",
    )?;
    let before = database_stamp(&path)?;
    db.execute_batch("INSERT INTO sample VALUES(1)")?;
    let after = database_stamp(&path)?;
    assert!(before.0 == after.0 && before.1 != after.1);
    Ok(())
}
