use anyhow::{bail, ensure, Context, Result};
use rusqlite::{
    backup::{Backup, StepResult},
    Connection, OpenFlags,
};
use serde_json::{json, Value as V};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use uuid::Uuid;
use wait_timeout::ChildExt;
pub type Id = Uuid;
pub fn read(p: impl AsRef<Path>) -> V {
    load(p).unwrap_or_default()
}
#[cfg(windows)]
fn windows_busy(error: &std::io::Error) -> bool {
    // ERROR_ACCESS_DENIED, SHARING_VIOLATION, LOCK_VIOLATION, DELETE_PENDING
    matches!(error.raw_os_error(), Some(5 | 32 | 33 | 303))
}
#[cfg(windows)]
fn read_json_bytes(p: &Path) -> std::io::Result<Vec<u8>> {
    // Replacement can temporarily leave the previous Windows file delete-pending.
    // Retry opening it, but keep the wait short on the UI thread.
    let started = Instant::now();
    let mut delay = Duration::from_millis(2);
    loop {
        match fs::read(p) {
            Err(e)
                if windows_busy(&e)
                    && !p.is_dir()
                    && started.elapsed() < Duration::from_millis(350) =>
            {
                std::thread::sleep(delay);
                delay = (delay * 2).min(Duration::from_millis(25));
            }
            other => return other,
        }
    }
}
fn load(p: impl AsRef<Path>) -> Result<V> {
    #[cfg(windows)]
    let result = read_json_bytes(p.as_ref());
    #[cfg(not(windows))]
    let result = fs::read(p);
    match result {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(V::Null),
        Err(e) => Err(e.into()),
    }
}
pub fn save(p: impl AsRef<Path>, v: &V) -> Result<()> {
    let p = p.as_ref();
    let folder = p.parent().context("path")?;
    fs::create_dir_all(folder)?;
    let mut tmp = tempfile::NamedTempFile::new_in(folder)?;
    serde_json::to_writer(&mut tmp, v)?;
    tmp.as_file().sync_all()?;
    #[cfg(not(windows))]
    tmp.persist(p)?;
    #[cfg(windows)]
    {
        // Close the writer before MoveFileEx. Windows may still be releasing
        // a reader or another writer. Retry the same synced file, never unlink
        // the destination or expose a partially written JSON document.
        let mut pending = tmp.into_temp_path();
        let start = Instant::now();
        let mut delay = Duration::from_millis(2);
        loop {
            match pending.persist(p) {
                Ok(()) => break,
                Err(err)
                    if windows_busy(&err.error)
                        && start.elapsed() < Duration::from_secs(2)
                        && !p.is_dir()
                        && !p.metadata().is_ok_and(|m| m.permissions().readonly()) =>
                {
                    pending = err.path;
                    std::thread::sleep(delay);
                    delay = (delay * 2).min(Duration::from_millis(50));
                }
                Err(err) => return Err(err.error.into()),
            }
        }
    }
    Ok(())
}
pub fn text(v: &V) -> &str {
    v.as_str().unwrap_or_default()
}
pub fn id(v: &V) -> Option<Id> {
    text(v).parse().ok()
}
const CLI: &str = ".gemini/antigravity-cli";
const INDEX: &str = "cache/last_conversations.json";
#[derive(Clone)]
pub struct Store {
    pub root: PathBuf,
    pub user: PathBuf,
}
impl Store {
    pub fn new() -> Result<Self> {
        let root = dirs::data_local_dir()
            .context("data directory")?
            .join("AgyDesk");
        let user = dirs::home_dir().context("home directory")?;
        fs::create_dir_all(&root)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
        }
        Ok(Self { root, user })
    }
    pub fn file(&self, group: &str, a: Id) -> PathBuf {
        self.root.join(group).join(format!("{a}.json"))
    }
    pub fn active(&self) -> Option<Id> {
        id(&read(self.root.join("selected.json")))
    }
    pub fn accounts(&self) -> Vec<Id> {
        let mut ids = vec![];
        for d in ["identities", "profiles"] {
            for f in fs::read_dir(self.root.join(d))
                .into_iter()
                .flatten()
                .flatten()
            {
                let Ok(kind) = f.file_type() else { continue };
                let path = f.path();
                let stem = match d {
                    "identities"
                        if kind.is_file() && path.extension().is_some_and(|x| x == "json") =>
                    {
                        path.file_stem()
                    }
                    "profiles" if kind.is_dir() => path.file_name(),
                    _ => continue,
                };
                if let Some(a) = stem.and_then(|x| x.to_str()?.parse::<Id>().ok()) {
                    ids.push(a)
                }
            }
        }
        if let Some(a) = self.active() {
            ids.push(a)
        }
        ids.sort();
        ids.dedup();
        ids
    }
    pub fn add(&self) -> Result<Id> {
        let a = Id::new_v4();
        fs::create_dir_all(self.root.join("profiles").join(a.to_string()))?;
        Ok(a)
    }
    pub fn home(&self, a: Id) -> PathBuf {
        if id(&read(self.root.join("keychain-account.json"))) == Some(a) {
            self.user.clone()
        } else {
            self.root.join("profiles").join(a.to_string())
        }
    }
    fn prepare(&self, a: Id) -> Result<PathBuf> {
        let home = self.home(a);
        ensure!(!home.is_symlink() || home == self.user, "invalid profile");
        if home == self.user {
            return Ok(home);
        }
        let cli = home.join(CLI);
        fs::create_dir_all(&cli)?;
        let _guard = self.wait_for_lock(&format!("config-{a}.lock"), Duration::from_secs(5))?;
        let config = self.user.join(".gemini/config");
        let dest = home.join(".gemini/config");
        fs::create_dir_all(&dest)?;
        for name in [
            "config.json",
            "mcp_config.json",
            "AGENTS.md",
            "skills",
            "plugins",
            "mcp",
            "sidecars",
            "node_modules",
        ] {
            let from = config.join(name);
            let to = dest.join(name);
            if !from.exists() || fs::read_link(&to).ok() == Some(from.clone()) {
                continue;
            }
            let old = home.join(format!("config-{}", Id::new_v4()));
            if to.symlink_metadata().is_ok() {
                fs::create_dir(&old)?;
                fs::rename(&to, old.join(name))?;
            }
            #[cfg(unix)]
            let result = std::os::unix::fs::symlink(&from, &to);
            #[cfg(windows)]
            let result = if from.is_dir() {
                std::os::windows::fs::symlink_dir(&from, &to)
            } else {
                std::os::windows::fs::symlink_file(&from, &to)
            };
            if let Err(err) = result {
                if old.exists() {
                    fs::rename(old.join(name), to)?
                }
                return Err(err).context("links");
            }
        }
        let settings = cli.join("settings.json");
        let shared = load(self.user.join(CLI).join("settings.json"))?;
        let mut local = load(&settings)?;
        ensure!(!settings.is_symlink(), "settings");
        if shared.is_object() && local.is_object() && shared != local {
            let original = home.join("settings.before-rust.json");
            if !original.exists() {
                save(original, &local)?
            }
        }
        if shared.is_object() {
            local = shared
        } else if text(&local["statusLine"]["command"]).contains("AgyDesk")
            || text(&local["statusLine"]["command"])
                .contains("助手.app/Contents/Resources/statusline.py")
        {
            local.as_object_mut().unwrap().remove("statusLine");
        }
        if local.is_object() && local != read(&settings) {
            save(settings, &local)?
        }
        Ok(home)
    }
    fn lock(&self, name: &str) -> Result<fs::File> {
        self.wait_for_lock(name, Duration::ZERO)
    }
    // Config and backup writers can queue. Duplicate refresh/switch requests
    // should still fail immediately rather than repeat the operation.
    fn wait_for_lock(&self, name: &str, limit: Duration) -> Result<fs::File> {
        let f = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.root.join(name))?;
        let start = Instant::now();
        loop {
            match f.try_lock() {
                Ok(()) => return Ok(f),
                Err(fs::TryLockError::WouldBlock) if start.elapsed() < limit => {
                    std::thread::sleep(Duration::from_millis(10))
                }
                Err(e) => return Err(e.into()),
            }
        }
    }
    fn command(&self, a: Id, gui: bool) -> Result<Command> {
        let home = self.prepare(a)?;
        let exe = if cfg!(windows) { "agy.exe" } else { "agy" };
        let bin = env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .chain([
                self.user.join(".local/bin"),
                self.user.join("bin"),
                "/opt/homebrew/bin".into(),
                "/usr/local/bin".into(),
            ])
            .filter(|p| p.is_absolute())
            .map(|p| p.join(exe))
            .find(|p| p.is_file())
            .context("CLI")?;
        let mut c = Command::new(bin);
        for (k, _) in env::vars_os() {
            if [
                "GEMINI_",
                "AGY_",
                "GOOGLE_",
                "ANTIGRAVITY_",
                "CLOUDSDK_",
                "XDG_",
            ]
            .iter()
            .any(|s| k.to_string_lossy().starts_with(s))
            {
                c.env_remove(k);
            }
        }
        if gui {
            c.current_dir(&self.root);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                c.creation_flags(0x08000000);
            }
            if let Some(proxy) = read(self.root.join("network.json"))["proxy"].as_str() {
                for k in ["HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy"] {
                    c.env(k, proxy);
                }
                c.env("NO_PROXY", "localhost,127.0.0.1,::1");
            }
        }
        if home != self.user {
            c.env("AGY_CLI_FORCE_FILE_TOKEN_STORAGE", "1");
            #[cfg(windows)]
            {
                c.env("USERPROFILE", &home)
                    .env("APPDATA", home.join("AppData/Roaming"))
                    .env("LOCALAPPDATA", home.join("AppData/Local"));
            }
        }
        c.env("HOME", home);
        Ok(c)
    }
    fn query(&self, a: Id, args: &[&str], timeout: u64) -> Result<Vec<u8>> {
        let output = tempfile::tempfile()?;
        let mut child = self
            .command(a, true)?
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(output.try_clone()?)
            .spawn()?;
        let Some(status) = child.wait_timeout(Duration::from_secs(timeout))? else {
            let _ = child.kill();
            let _ = child.wait();
            bail!("timeout")
        };
        ensure!(
            status.success(),
            "{}",
            if args[0] == "login" { "login" } else { "usage" }
        );
        use std::io::{Read, Seek};
        let mut output = output;
        output.rewind()?;
        let mut bytes = vec![];
        output.take(2_000_001).read_to_end(&mut bytes)?;
        ensure!(bytes.len() <= 2_000_000, "response too large");
        Ok(bytes)
    }
    pub fn refresh(&self, a: Id, login: bool) -> Result<()> {
        let _guard = self
            .lock(&format!("refresh-{a}.lock"))
            .context("refresh busy")?;
        if login {
            self.query(a, &["login"], 180)?;
        }
        let status =
            String::from_utf8_lossy(&self.query(a, &["login", "--status"], 15)?).into_owned();
        let email = status
            .split_whitespace()
            .map(|s| s.trim_matches(|c: char| matches!(c, '<' | '>' | '(' | ')' | ',' | ';' | '"')))
            .find(|s| {
                s.len() < 255
                    && !s.chars().any(char::is_control)
                    && s.split_once('@').is_some_and(|(local, domain)| {
                        !local.is_empty() && !domain.is_empty() && !domain.contains('@')
                    })
            })
            .context("login")?;
        let identity = self.file("identities", a);
        let cache = self.file("usage", a);
        let old = read(&identity);
        if text(&old["email"]) != email && cache.exists() {
            fs::remove_file(&cache)?;
        }
        save(
            identity,
            &json!({"email":email,"checked":chrono::Utc::now().timestamp()}),
        )?;
        let response: V = serde_json::from_slice(&self.query(a, &["usage", "--json"], 35)?)?;
        let data = &response["command"]["data"];
        let rows = rows(data)?;
        let last = read(&cache);
        let plan = data["plan_tier"]
            .as_str()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .or_else(|| last["plan"].as_str())
            .unwrap_or("");
        save(
            cache,
            &json!({"rows":rows,"plan":plan,"updated":chrono::Utc::now().timestamp()}),
        )
    }
    pub fn switch(&self, a: Id) -> Result<()> {
        let _guard = self.lock("switch-account.lock")?;
        ensure!(
            !text(&read(self.file("identities", a))["email"]).is_empty(),
            "login"
        );
        self.prepare(a)?;
        let selected = self.root.join("selected.json");
        if let Some(prev) = id(&load(&selected)?).filter(|&v| v != a) {
            if let Some((project, db)) = latest(&self.home(prev))? {
                let cli = self.home(a).join(CLI);
                let folder = cli.join("conversations");
                ensure!(!folder.is_symlink(), "folder");
                let target = folder.join(db.file_name().unwrap());
                ensure!(!target.is_symlink(), "target");
                // Never redirect a working resume index to an unreadable database.
                if target.try_exists()? {
                    let existing = read_conversation(&target).context("conversation")?;
                    check_conversation(&existing).context("conversation")?;
                } else {
                    snapshot(&db, &target).context("conversation")?;
                }
                let index = cli.join(INDEX);
                let mut entries = load(&index)?;
                ensure!(entries.is_null() || entries.is_object(), "index");
                entries[project] = json!(db.file_stem().unwrap().to_str());
                save(index, &entries)?;
            }
        }
        save(selected, &json!(a.to_string()))
    }
    pub fn terminal(&self, args: &[std::ffi::OsString]) -> Result<i32> {
        let a = self
            .active()
            .context("Select an account in AgyDesk first")?;
        let interactive = args.is_empty()
            || matches!(
                args[0].to_str(),
                Some("-c" | "--continue" | "-r" | "--resume" | "--conversation")
            );
        let dir = self.home(a).join(CLI).join("conversations");
        let mut before = std::collections::HashMap::new();
        if interactive && !dir.is_symlink() {
            for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if valid_db(&path) {
                    if let Ok(stamp) = database_stamp(&path) {
                        before.insert(path, stamp);
                    }
                }
            }
        }
        let code = self
            .command(a, false)?
            .args(args)
            .status()?
            .code()
            .unwrap_or(1);
        if interactive && !dir.is_symlink() {
            for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
                let db = entry.path();
                if !valid_db(&db)
                    || before
                        .get(&db)
                        .is_some_and(|old| database_stamp(&db).is_ok_and(|now| now == *old))
                {
                    continue;
                }
                self.backup_conversation(a, &db)?;
            }
        }
        Ok(code)
    }
    fn backup_conversation(&self, a: Id, db: &Path) -> Result<()> {
        let stem = db
            .file_stem()
            .and_then(|v| v.to_str())
            .context("conversation name")?;
        let cid: Id = stem.parse()?;
        let _guard =
            self.wait_for_lock(&format!("backup-{a}-{cid}.lock"), Duration::from_secs(15))?;
        let folder = self.root.join("backups").join(a.to_string()).join(stem);
        fs::create_dir_all(&folder)?;
        let mut files = Vec::new();
        for entry in fs::read_dir(&folder)? {
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_file() || path.extension().is_none_or(|v| v != "db") {
                continue;
            }
            if let Some(stamp) = path
                .file_stem()
                .and_then(|v| v.to_str())
                .and_then(|s| s.parse::<u64>().ok())
            {
                files.push((stamp, path));
            }
        }
        files.sort_unstable();
        let now = chrono::Utc::now().timestamp_nanos_opt().context("clock")? as u64;
        let stamp = match files.last() {
            Some((last, _)) => now.max(last.checked_add(1).context("backup timestamp")?),
            None => now,
        };
        // Keep all old backups until the new snapshot has been checked and committed.
        snapshot(db, &folder.join(format!("{stamp}.db")))?;
        for (_, path) in files.iter().rev().skip(2) {
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }
}
// Compare the two states directly. Filesystem timestamps can be coarser
// than the process clock. The SQLite header includes its change counter,
// and WAL mode may commit without touching the main database at all.
#[derive(PartialEq)]
struct FileStamp {
    modified: std::time::SystemTime,
    size: u64,
    header: [u8; 32],
}
fn file_stamp(path: &Path) -> std::io::Result<FileStamp> {
    use std::io::Read;
    let meta = path.symlink_metadata()?;
    if !meta.is_file() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let mut header = [0; 32];
    fs::File::open(path)?.read_exact(&mut header[..meta.len().min(32) as usize])?;
    Ok(FileStamp {
        modified: meta.modified()?,
        size: meta.len(),
        header,
    })
}
fn database_stamp(path: &Path) -> std::io::Result<(FileStamp, Option<FileStamp>)> {
    let wal = match file_stamp(&path.with_extension("db-wal")) {
        Ok(stamp) => Some(stamp),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => return Err(err),
    };
    Ok((file_stamp(path)?, wal))
}
fn valid_db(p: &Path) -> bool {
    p.extension().is_some_and(|x| x == "db")
        && p.file_stem()
            .and_then(|s| s.to_str()?.parse::<Id>().ok())
            .is_some()
        && !p.is_symlink()
        && p.is_file()
}
fn latest(home: &Path) -> Result<Option<(String, PathBuf)>> {
    let cli = home.join(CLI);
    let folder = cli.join("conversations");
    if folder.is_symlink() {
        return Ok(None);
    }
    let index = load(cli.join(INDEX))?;
    Ok(index
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(project, v)| {
            let p = Path::new(project);
            let file = folder.join(format!("{}.db", id(v)?));
            if !p.is_absolute() || !p.is_dir() || !valid_db(&file) {
                return None;
            }
            let (main, wal) = database_stamp(&file).ok()?;
            let modified = wal
                .filter(|w| w.size > 32)
                .map_or(main.modified, |w| w.modified.max(main.modified));
            Some((modified, project.clone(), file))
        })
        .max()
        .map(|(_, p, f)| (p, f)))
}
fn read_conversation(path: &Path) -> Result<Connection> {
    ensure!(
        path.is_file() && !path.is_symlink() && path.metadata()?.len() >= 100,
        "invalid conversation"
    );
    Ok(Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?)
}
fn check_conversation(db: &Connection) -> Result<()> {
    ensure!(
        db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? == "ok",
        "integrity"
    );
    ensure!(
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table')",
            [],
            |r| r.get::<_, bool>(0)
        )?,
        "empty conversation"
    );
    Ok(())
}
fn snapshot(src: &Path, dest: &Path) -> Result<()> {
    let folder = dest.parent().unwrap();
    fs::create_dir_all(folder)?;
    let stage = tempfile::NamedTempFile::new_in(folder)?;
    let source = read_conversation(src)?;
    let mut out = Connection::open(stage.path())?;
    let backup = Backup::new(&source, &mut out)?;
    let start = Instant::now();
    loop {
        ensure!(start.elapsed() < Duration::from_secs(12), "busy");
        match backup.step(128)? {
            StepResult::Done => break,
            StepResult::More => continue,
            _ => std::thread::sleep(Duration::from_millis(40)),
        }
    }
    drop(backup);
    check_conversation(&out)?;
    drop(out);
    stage.persist_noclobber(dest)?;
    Ok(())
}
pub fn rows(data: &V) -> Result<Vec<V>> {
    let mut out = vec![];
    for group in data["groups"].as_array().context("usage")? {
        for b in group["buckets"].as_array().into_iter().flatten() {
            let key = text(&b["id"]).trim();
            if key.is_empty() || out.iter().any(|r: &V| r["name"] == key) {
                continue;
            }
            let mut row = json!({"name":key,"reset":text(&b["reset_time"])});
            if b["disabled"] == true {
                row["availability"] = json!("disabled")
            } else if let Some(f) = b["remaining_fraction"]
                .as_f64()
                .filter(|n| (0.0..=1.0).contains(n))
            {
                row["remaining"] = json!(if f > 0.0 && f < 0.01 {
                    "<1%".to_string()
                } else if f > 0.99 && f < 1.0 {
                    ">99%".to_string()
                } else if f == 0.0 {
                    "0%".to_string()
                } else {
                    format!("{:.0}%", 100.0 * f)
                });
            } else if let Some(n) = b["remaining_amount"].as_f64().filter(|v| *v >= 0.) {
                row["remaining"] = json!(if n == 0.0 {
                    "0".to_owned()
                } else {
                    b["remaining_amount"].to_string()
                })
            } else {
                continue;
            }
            out.push(row)
        }
    }
    ensure!(!out.is_empty(), "usage");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (tempfile::TempDir, Store) {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store {
            user: tmp.path().join("user"),
            root: tmp.path().join("data"),
        };
        fs::create_dir_all(&store.user).unwrap();
        (tmp, store)
    }
    #[test]
    fn quota_missing_and_tiny() {
        let data = json!({"groups":[{"buckets":[{"id":"abc","remaining_fraction":0.001},{"id":"abc","remaining_fraction":0.3},{"id":"missing"},{"id":"3p-5h","disabled":true},{"id":"3p-weekly","remaining_fraction":0}]}]});
        let parsed = rows(&data).unwrap();
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0]["remaining"], "<1%");
        assert_eq!(parsed[1]["availability"], "disabled");
        assert_eq!(parsed[2]["remaining"], "0%");
    }
    #[test]
    fn malformed_response() {
        assert!(rows(&json!({"groups":[]})).is_err());
        assert!(
            rows(&json!({"groups":[{"buckets":[{"id":"gemini","remaining_fraction":5}]}]}))
                .is_err()
        );
    }
    #[test]
    fn separate_profiles_shared_settings() -> Result<()> {
        let (_temp, s) = fixture();
        let a = s.add()?;
        let b = s.add()?;
        assert_ne!(s.home(a), s.home(b));
        let settings = json!({"theme":"dark"});
        save(s.user.join(CLI).join("settings.json"), &settings)?;
        for x in [a, b] {
            let home = s.prepare(x)?;
            assert_eq!(read(home.join(CLI).join("settings.json")), settings);
        }
        save(s.root.join("keychain-account.json"), &json!(a.to_string()))?;
        assert_eq!(s.home(a), s.user);
        assert_ne!(s.home(b), s.user);
        Ok(())
    }
    #[test]
    fn unsigned_switch_does_not_change_selection() -> Result<()> {
        let (_t, s) = fixture();
        let a = s.add()?;
        let b = s.add()?;
        save(s.root.join("selected.json"), &json!(a.to_string()))?;
        assert!(s.switch(b).is_err());
        assert_eq!(s.active(), Some(a));
        Ok(())
    }
    #[test]
    fn switch_preserves_newer_target_and_other_projects() -> Result<()> {
        let (_t, s) = fixture();
        let a = s.add()?;
        let b = s.add()?;
        let cid = Id::new_v4();
        let project = s.user.to_str().unwrap();
        let rel = format!("conversations/{cid}.db");
        let src = s.home(a).join(CLI);
        let dest = s.home(b).join(CLI);
        fs::create_dir_all(src.join("conversations"))?;
        let db = Connection::open(src.join(&rel))?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL;CREATE TABLE task(id);INSERT INTO task VALUES(1);",
        )?;
        save(src.join(INDEX), &json!({project:cid.to_string()}))?;
        save(dest.join(INDEX), &json!({"other":"keep"}))?;
        save(
            s.file("identities", b),
            &json!({"email":"test@example.org"}),
        )?;
        for n in [1, 2] {
            save(s.root.join("selected.json"), &json!(a.to_string()))?;
            s.switch(b)?;
            assert_eq!(s.active(), Some(b));
            let target = Connection::open(dest.join(&rel))?;
            assert_eq!(
                target.query_row("SELECT id FROM task", [], |r| r.get::<_, i32>(0))?,
                n
            );
            target.execute_batch("UPDATE task SET id=2")?;
            assert_eq!(read(dest.join(INDEX))["other"], "keep");
            assert_eq!(read(dest.join(INDEX))[project], cid.to_string());
        }
        Ok(())
    }
    #[test]
    fn corrupt_snapshot_fails_closed() -> Result<()> {
        let (t, _s) = fixture();
        let f = t.path().join("bad");
        fs::write(&f, b"not a database")?;
        let out = t.path().join("backup");
        assert!(snapshot(&f, &out).is_err());
        assert!(!out.exists());
        Ok(())
    }
}

#[cfg(test)]
mod boundaries;
