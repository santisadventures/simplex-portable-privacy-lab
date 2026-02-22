use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use chrono::Local;
use ctrlc;
use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use rand::rngs::OsRng;
use rpassword::read_password;
use serde::{Deserialize, Serialize};
use std::env;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::io;
use std::io::Read;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

const APP_DIR: &str = ".securechat";
const CONFIG_FILE: &str = "config.json";
const STATE_FILE: &str = "state.json";
const DELETE_AFTER_SECONDS: u64 = 900;
const POLL_INTERVAL_SECONDS: u64 = 3;
const TAIL_WAIT_SECONDS: &str = "20";

#[derive(Debug, Serialize, Deserialize)]
struct AuthConfig {
    usb_label: String,
    max_attempts: u8,
    password_hash: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct AuthState {
    failed_attempts: u8,
}

fn app_dir(usb_root: &Path) -> PathBuf {
    usb_root.join(APP_DIR)
}

fn config_path(usb_root: &Path) -> PathBuf {
    app_dir(usb_root).join(CONFIG_FILE)
}

fn state_path(usb_root: &Path) -> PathBuf {
    app_dir(usb_root).join(STATE_FILE)
}

fn usage() {
    eprintln!("Usage:");
    eprintln!("  simplex_usb_portable init <usb_root> <usb_label> <password>");
    eprintln!("  simplex_usb_portable unlock <usb_root> <password>");
    eprintln!("  simplex_usb_portable simplex-check <simplex_bin>");
}

fn save_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let payload = serde_json::to_string_pretty(value).map_err(|e| format!("json encode: {e}"))?;
    fs::write(path, payload).map_err(|e| format!("write {}: {e}", path.display()))
}

fn load_config(usb_root: &Path) -> Result<AuthConfig, String> {
    let p = config_path(usb_root);
    let raw = fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("invalid config {}: {e}", p.display()))
}

fn load_state(usb_root: &Path) -> Result<AuthState, String> {
    let p = state_path(usb_root);
    if !p.exists() {
        return Ok(AuthState { failed_attempts: 0 });
    }
    let raw = fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("invalid state {}: {e}", p.display()))
}

fn wipe_usb_contents(usb_root: &Path) -> Result<(), String> {
    let allow = env::var("SECURECHAT_ALLOW_WIPE").unwrap_or_default() == "1";
    if !allow {
        return Err(
            "wipe blocked for safety (set SECURECHAT_ALLOW_WIPE=1 to enable real wipe)".to_string(),
        );
    }
    let entries =
        fs::read_dir(usb_root).map_err(|e| format!("read_dir {}: {e}", usb_root.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("read_dir entry error: {e}"))?;
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == ".Spotlight-V100" || name == ".fseventsd" || name == ".Trashes" {
            continue;
        }
        if path.is_dir() {
            fs::remove_dir_all(&path).map_err(|e| format!("remove dir {}: {e}", path.display()))?;
        } else {
            fs::remove_file(&path).map_err(|e| format!("remove file {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

fn cmd_init(usb_root: &Path, usb_label: &str, password: &str) -> Result<(), String> {
    if password.len() < 8 {
        return Err("password must have at least 8 chars".to_string());
    }
    fs::create_dir_all(app_dir(usb_root)).map_err(|e| format!("create app dir: {e}"))?;
    let salt = SaltString::generate(&mut OsRng);
    let argon = Argon2::default();
    let hash = argon
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| format!("hash error: {e}"))?
        .to_string();
    let cfg = AuthConfig {
        usb_label: usb_label.to_string(),
        max_attempts: 5,
        password_hash: hash,
    };
    let st = AuthState { failed_attempts: 0 };
    save_json(&config_path(usb_root), &cfg)?;
    save_json(&state_path(usb_root), &st)?;
    println!("Initialized auth for {usb_label} at {}", usb_root.display());
    Ok(())
}

fn cmd_unlock(usb_root: &Path, password: &str) -> Result<(), String> {
    let cfg = load_config(usb_root)?;
    let mut st = load_state(usb_root)?;
    let parsed_hash = PasswordHash::new(&cfg.password_hash)
        .map_err(|e| format!("stored hash parse error: {e}"))?;
    let argon = Argon2::default();

    if argon
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
    {
        st.failed_attempts = 0;
        save_json(&state_path(usb_root), &st)?;
        println!("Unlocked USB {}", cfg.usb_label);
        return Ok(());
    }

    st.failed_attempts = st.failed_attempts.saturating_add(1);
    save_json(&state_path(usb_root), &st)?;
    let remaining = cfg.max_attempts.saturating_sub(st.failed_attempts);
    eprintln!("Invalid password. Remaining attempts: {remaining}");

    if st.failed_attempts >= cfg.max_attempts {
        eprintln!("Max attempts reached. Triggering wipe.");
        wipe_usb_contents(usb_root)?;
    }
    Err("unlock failed".to_string())
}

fn parse_path(raw: &str) -> Result<PathBuf, io::Error> {
    let p = PathBuf::from(raw);
    if p.exists() && p.is_dir() {
        Ok(p)
    } else {
        Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("directory not found: {}", p.display()),
        ))
    }
}

fn try_detect_usb_root_from_exe() -> Result<PathBuf, String> {
    if let Ok(root) = env::var("SECURECHAT_USB_ROOT") {
        let p = PathBuf::from(root);
        if p.exists() && p.is_dir() {
            return Ok(p);
        }
    }
    let exe = env::current_exe().map_err(|e| format!("cannot resolve current exe path: {e}"))?;
    let parent = exe
        .parent()
        .ok_or_else(|| "cannot resolve executable parent directory".to_string())?;
    Ok(parent.to_path_buf())
}

fn load_label_or_default(usb_root: &Path) -> String {
    match load_config(usb_root) {
        Ok(cfg) => cfg.usb_label,
        Err(_) => usb_root
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("USB")
            .to_string(),
    }
}

fn peer_alias_for_label(label: &str) -> &'static str {
    let normalized = label.trim().to_ascii_uppercase();
    if normalized == "SESSION_A" || normalized == "A" {
        "SESSION_B"
    } else {
        "SESSION_A"
    }
}

fn resolve_simplex_bin(usb_root: &Path) -> Result<String, String> {
    if let Ok(path) = env::var("SIMPLEX_BIN") {
        let p = PathBuf::from(path.clone());
        if p.exists() {
            return Ok(path);
        }
    }
    let bundled = usb_root.join(".securechat/runtime/simplex-chat");
    if bundled.exists() {
        return Ok(bundled.to_string_lossy().to_string());
    }
    if let Ok(home) = env::var("HOME") {
        let local = PathBuf::from(home).join(".local/bin/simplex-chat");
        if local.exists() {
            return Ok(local.to_string_lossy().to_string());
        }
    }
    Ok("simplex-chat".to_string())
}

fn simplex_backup_dir(usb_root: &Path) -> Result<PathBuf, String> {
    let p = usb_root.join(".securechat/simplex_backup");
    fs::create_dir_all(&p).map_err(|e| format!("cannot create simplex backup dir: {e}"))?;
    Ok(p)
}

fn simplex_runtime_dir(label: &str) -> Result<PathBuf, String> {
    let safe = label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("time error: {e}"))?
        .as_millis();
    let base = env::temp_dir().join(format!("securechat-runtime-{safe}-{ts}"));
    fs::create_dir_all(&base).map_err(|e| format!("cannot create runtime dir: {e}"))?;
    Ok(base)
}

fn copy_if_exists(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.exists() {
        return Ok(());
    }
    // Avoid macOS copyfile() xattr issues on exFAT by streaming bytes.
    let mut r = fs::File::open(src).map_err(|e| format!("open {}: {e}", src.display()))?;
    let mut w = fs::File::create(dst).map_err(|e| format!("create {}: {e}", dst.display()))?;
    std::io::copy(&mut r, &mut w)
        .map_err(|e| format!("copy-bytes {} -> {}: {e}", src.display(), dst.display()))?;
    Ok(())
}

fn atomic_copy(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.exists() {
        return Ok(());
    }
    let tmp = dst.with_extension("tmp");
    // Same streaming copy to avoid xattr-related failures.
    let mut r = fs::File::open(src).map_err(|e| format!("open {}: {e}", src.display()))?;
    let mut w = fs::File::create(&tmp).map_err(|e| format!("create {}: {e}", tmp.display()))?;
    std::io::copy(&mut r, &mut w)
        .map_err(|e| format!("copy-bytes {} -> {}: {e}", src.display(), tmp.display()))?;
    fs::rename(&tmp, dst)
        .map_err(|e| format!("rename {} -> {}: {e}", tmp.display(), dst.display()))?;
    Ok(())
}

fn sync_backup_to_runtime(usb_root: &Path, runtime_db_prefix: &Path) -> Result<(), String> {
    let backup = simplex_backup_dir(usb_root)?;
    let runtime_dir = runtime_db_prefix
        .parent()
        .ok_or_else(|| "invalid runtime prefix".to_string())?;
    fs::create_dir_all(runtime_dir).map_err(|e| format!("runtime mkdir: {e}"))?;

    let names = [
        "simplex_v1_chat.db",
        "simplex_v1_agent.db",
        "simplex_v1_chat.db-wal",
        "simplex_v1_chat.db-shm",
        "simplex_v1_agent.db-wal",
        "simplex_v1_agent.db-shm",
        "simplex_v1_chat.db-journal",
        "simplex_v1_agent.db-journal",
    ];
    for name in names {
        copy_if_exists(&backup.join(name), &runtime_dir.join(name))?;
    }
    Ok(())
}

fn sync_runtime_to_backup(usb_root: &Path, runtime_db_prefix: &Path) -> Result<(), String> {
    let backup = simplex_backup_dir(usb_root)?;
    let runtime_dir = runtime_db_prefix
        .parent()
        .ok_or_else(|| "invalid runtime prefix".to_string())?;
    fs::create_dir_all(&backup).map_err(|e| format!("backup mkdir: {e}"))?;

    let names = [
        "simplex_v1_chat.db",
        "simplex_v1_agent.db",
        "simplex_v1_chat.db-wal",
        "simplex_v1_chat.db-shm",
        "simplex_v1_agent.db-wal",
        "simplex_v1_agent.db-shm",
        "simplex_v1_chat.db-journal",
        "simplex_v1_agent.db-journal",
    ];
    for name in names {
        atomic_copy(&runtime_dir.join(name), &backup.join(name))?;
    }
    Ok(())
}

fn simplex_db_prefix(usb_root: &Path, label: &str) -> Result<PathBuf, String> {
    let runtime = simplex_runtime_dir(label)?;
    let prefix = runtime.join("simplex_v1");
    sync_backup_to_runtime(usb_root, &prefix)?;
    Ok(prefix)
}

fn ensure_simplex_storage_writable(db_prefix: &Path) -> Result<(), String> {
    let parent = db_prefix
        .parent()
        .ok_or_else(|| "invalid simplex db prefix".to_string())?;
    fs::create_dir_all(parent).map_err(|e| format!("cannot create simplex dir: {e}"))?;

    let mut targets = vec![
        parent.join("simplex_v1_chat.db"),
        parent.join("simplex_v1_agent.db"),
        parent.join("simplex_v1_chat.db-wal"),
        parent.join("simplex_v1_chat.db-shm"),
        parent.join("simplex_v1_agent.db-wal"),
        parent.join("simplex_v1_agent.db-shm"),
    ];
    targets.push(parent.join("simplex_v1_chat.db-journal"));
    targets.push(parent.join("simplex_v1_agent.db-journal"));

    for path in targets {
        if !path.exists() {
            continue;
        }
        let meta = fs::metadata(&path).map_err(|e| format!("metadata {}: {e}", path.display()))?;
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            fs::set_permissions(&path, perms)
                .map_err(|e| format!("set_permissions {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

fn run_simplex_cmd(
    simplex_bin: &str,
    usb_root: &Path,
    display_name: &str,
    cli_cmd: &str,
    wait_seconds: &str,
) -> Result<String, String> {
    static SIMPLEX_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    let lock = SIMPLEX_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock
        .lock()
        .map_err(|_| "internal lock error while running SimpleX".to_string())?;

    let db = simplex_db_prefix(usb_root, display_name)?;
    ensure_simplex_storage_writable(&db)?;
    let output = Command::new(simplex_bin)
        .arg("-d")
        .arg(db.to_string_lossy().to_string())
        .arg("-y")
        .arg("--create-bot-display-name")
        .arg(display_name)
        .arg("-e")
        .arg(cli_cmd)
        .arg("-t")
        .arg(wait_seconds)
        .output()
        .map_err(|e| format!("cannot execute SimpleX CLI: {e}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let runtime_dir = db
        .parent()
        .ok_or_else(|| "invalid runtime prefix parent".to_string())?
        .to_path_buf();

    if output.status.success() {
        let _ = sync_runtime_to_backup(usb_root, &db);
        let _ = fs::remove_dir_all(&runtime_dir);
        let combined = format!("{}\n{}", stdout.trim(), stderr.trim());
        let combined_lc = combined.to_lowercase();
        if combined_lc.contains("no contact") || combined_lc.contains("error:") {
            return Err(format!("SimpleX error:\n{}", combined.trim()));
        }
        if stderr.trim().is_empty() {
            Ok(stdout)
        } else if stdout.trim().is_empty() {
            Ok(stderr)
        } else {
            Ok(format!("{stdout}\n{stderr}"))
        }
    } else {
        let _ = fs::remove_dir_all(&runtime_dir);
        Err(format!(
            "SimpleX error:\n{}\n{}",
            stdout.trim(),
            stderr.trim()
        ))
    }
}

fn extract_relevant_tail_lines(raw: &str) -> Vec<String> {
    raw.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .filter(|l| !l.starts_with("Current user:"))
        .map(|l| l.to_string())
        .collect()
}

fn now_stamp() -> String {
    Local::now().format("%Y/%m/%d %H:%M").to_string()
}

fn parse_simplex_peer_incoming(raw_line: &str, peer: &str) -> Option<String> {
    let line = raw_line.trim();
    let (left, msg) = line.split_once("> ")?;
    let sender = left.split_whitespace().last()?.trim();
    if sender != peer {
        return None;
    }
    let message = msg.trim().to_string();
    if is_system_message(&message) {
        return None;
    }
    Some(message)
}

fn format_chat_line(sender: &str, message: &str) -> String {
    format!("{} {}: {}", now_stamp(), sender, message)
}

fn is_system_message(message: &str) -> bool {
    let m = message.trim();
    let patterns = [
        "This conversation is protected",
        "Disappearing messages:",
        "Full deletion:",
        "Message reactions:",
        "Voice messages:",
        "Audio/video calls:",
        "chat banner",
    ];
    patterns.iter().any(|p| m.contains(p))
}

fn make_delete_prefix(message: &str) -> String {
    let compact = message.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = compact.trim();
    let mut out = String::new();
    for ch in trimmed.chars().take(32) {
        if ch != '\n' && ch != '\r' {
            out.push(ch);
        }
    }
    out
}

fn schedule_delete_sent_message(
    sp: SimplexPtyHandle,
    peer: String,
    message: String,
) {
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(DELETE_AFTER_SECONDS));
        let prefix = make_delete_prefix(&message);
        if prefix.is_empty() {
            return;
        }
        let delete_cmd = format!("\\ @{} {}", peer, prefix);
        simplex_pty_send_handle(&sp, &delete_cmd);
    });
}

fn sync_pending_messages(simplex_bin: &str, usb_root: &Path, label: &str) {
    let peer = peer_alias_for_label(label);
    println!("Sincronizando mensajes pendientes...");
    let tail_cmd = format!("/tail @{} 50", peer);
    match run_simplex_cmd(simplex_bin, usb_root, label, &tail_cmd, "6") {
        Ok(out) => {
            let lines = extract_relevant_tail_lines(&out);
            let mut found = false;
            for raw in lines {
                if let Some(msg) = parse_simplex_peer_incoming(&raw, peer) {
                    println!("{}", format_chat_line(peer, &msg));
                    found = true;
                }
            }
            if !found {
                println!("Sin mensajes nuevos.");
            }
        }
        Err(e) => eprintln!("{e}"),
    }
    println!();
}

// Receiver loop is handled by the PTY-backed simplex-chat instance.

fn strip_ansi(s: &str) -> String {
    let bytes = strip_ansi_escapes::strip(s.as_bytes());
    String::from_utf8_lossy(&bytes).to_string()
}

struct Dedupe {
    seen: HashSet<String>,
    order: VecDeque<String>,
    cap: usize,
}

impl Dedupe {
    fn new(cap: usize) -> Self {
        Self {
            seen: HashSet::new(),
            order: VecDeque::new(),
            cap,
        }
    }

    fn is_new(&mut self, key: String) -> bool {
        if self.seen.contains(&key) {
            return false;
        }
        self.seen.insert(key.clone());
        self.order.push_back(key);
        while self.order.len() > self.cap {
            if let Some(old) = self.order.pop_front() {
                self.seen.remove(&old);
            }
        }
        true
    }
}

struct SimplexPty {
    writer: Arc<Mutex<Box<dyn std::io::Write + Send>>>,
    runtime_db_prefix: PathBuf,
    running: Arc<AtomicBool>,
}

#[derive(Clone)]
struct SimplexPtyHandle {
    writer: Arc<Mutex<Box<dyn std::io::Write + Send>>>,
    running: Arc<AtomicBool>,
}

fn start_simplex_pty(
    simplex_bin: &str,
    usb_root: &Path,
    label: &str,
    peer: &str,
    dedupe: Arc<Mutex<Dedupe>>,
) -> Result<SimplexPty, String> {
    let db = simplex_db_prefix(usb_root, label)?;
    ensure_simplex_storage_writable(&db)?;
    let _runtime_dir = db
        .parent()
        .ok_or_else(|| "invalid runtime prefix parent".to_string())?
        .to_path_buf();

    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: 30,
            cols: 120,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| format!("openpty failed: {e}"))?;

    let mut cmd = CommandBuilder::new(simplex_bin);
    cmd.arg("-d");
    cmd.arg(db.to_string_lossy().to_string());
    cmd.arg("-y");
    cmd.arg("--create-bot-display-name");
    cmd.arg(label);

    let mut child = pair
        .slave
        .spawn_command(cmd)
        .map_err(|e| format!("spawn simplex-chat failed: {e}"))?;

    let mut reader = pair
        .master
        .try_clone_reader()
        .map_err(|e| format!("pty reader clone failed: {e}"))?;
    let writer = pair
        .master
        .take_writer()
        .map_err(|e| format!("pty take writer failed: {e}"))?;
    let writer = Arc::new(Mutex::new(writer));

    let running = Arc::new(AtomicBool::new(true));
    let running_bg = Arc::clone(&running);
    let sp_handle_bg = SimplexPtyHandle {
        writer: Arc::clone(&writer),
        running: Arc::clone(&running),
    };

    let peer = peer.to_string();
    thread::spawn(move || {
        let mut buf_str = String::new();
        let mut buf = [0u8; 4096];
        while running_bg.load(Ordering::Relaxed) {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    let chunk = String::from_utf8_lossy(&buf[..n]).to_string();
                    let clean = strip_ansi(&chunk);
                    buf_str.push_str(&clean);
                    while let Some(idx) = buf_str.find('\n') {
                        let line = buf_str[..idx].trim().to_string();
                        buf_str = buf_str[idx + 1..].to_string();
                        if line.is_empty() {
                            continue;
                        }
                        if let Some(msg) = parse_simplex_peer_incoming(&line, &peer) {
                            let key = format!("IN:{peer}:{line}");
                            let mut d = match dedupe.lock() {
                                Ok(v) => v,
                                Err(_) => continue,
                            };
                            if !d.is_new(key) {
                                continue;
                            }
                            drop(d);
                            println!("\n{}", format_chat_line(&peer, &msg));
                            print!("mensaje> ");
                            let _ = io::stdout().flush();
                            // Treat printed inbound messages as "read": delete after TTL.
                            schedule_delete_sent_message(
                                sp_handle_bg.clone(),
                                peer.clone(),
                                msg.clone(),
                            );
                        }
                    }
                }
                Err(_) => break,
            }
        }
        let _ = child.wait();
    });

    Ok(SimplexPty {
        writer,
        runtime_db_prefix: db,
        running,
    })
}

fn simplex_pty_send(sp: &SimplexPty, line: &str) {
    if let Ok(mut w) = sp.writer.lock() {
        let _ = w.write_all(format!("{line}\n").as_bytes());
        let _ = w.flush();
    }
}

fn simplex_pty_send_handle(sp: &SimplexPtyHandle, line: &str) {
    if let Ok(mut w) = sp.writer.lock() {
        let _ = w.write_all(format!("{line}\n").as_bytes());
        let _ = w.flush();
    }
}

fn make_pty_handle(sp: &SimplexPty) -> SimplexPtyHandle {
    SimplexPtyHandle {
        writer: Arc::clone(&sp.writer),
        running: Arc::clone(&sp.running),
    }
}

fn poll_tail_loop(sp: SimplexPtyHandle, peer_alias: String) {
    thread::spawn(move || {
        while sp.running.load(Ordering::Relaxed) {
            simplex_pty_send_handle(&sp, &format!("/tail @{} 50", peer_alias));
            for _ in 0..POLL_INTERVAL_SECONDS {
                if !sp.running.load(Ordering::Relaxed) {
                    return;
                }
                thread::sleep(Duration::from_secs(1));
            }
        }
    });
}

fn interactive_ui() -> Result<(), String> {
    let usb_root = try_detect_usb_root_from_exe()?;
    let label = load_label_or_default(&usb_root);

    println!();
    println!("==============================");
    println!(" SecureChat USB - Chat macOS");
    println!(" USB: {label}");
    println!("==============================");
    println!();

    print!("Password USB: ");
    io::stdout()
        .flush()
        .map_err(|e| format!("stdout flush: {e}"))?;
    let password = read_password().map_err(|e| format!("password read error: {e}"))?;
    if password.trim().is_empty() {
        return Err("password vacio".to_string());
    }

    cmd_unlock(&usb_root, password.trim())?;
    println!();
    println!("Desbloqueado correctamente.");
    println!();
    let simplex_bin = resolve_simplex_bin(&usb_root)?;
    cmd_simplex_check(&simplex_bin)?;
    let peer_alias = peer_alias_for_label(&label);

    println!("Ctrl+C para salir.");
    println!("Destino fijo: {peer_alias}");
    println!("Escribi tu mensaje y presiona Enter.");
    println!("Comandos: /sync, /help, /quit");
    println!();

    // Keep a small dedupe window so /tail polling doesn't spam repeats.
    let dedupe = Arc::new(Mutex::new(Dedupe::new(1000)));
    // Start a real interactive simplex-chat in a PTY so it actually receives messages.
    let sp = start_simplex_pty(
        &simplex_bin,
        &usb_root,
        &label,
        peer_alias,
        Arc::clone(&dedupe),
    )?;
    let sp_h = make_pty_handle(&sp);

    // Persist DB even if user exits with Ctrl+C.
    {
        let usb_root = usb_root.clone();
        let runtime_db_prefix = sp.runtime_db_prefix.clone();
        let running = Arc::clone(&sp.running);
        let sp_h2 = sp_h.clone();
        ctrlc::set_handler(move || {
            running.store(false, Ordering::Relaxed);
            simplex_pty_send_handle(&sp_h2, "/quit");
            let _ = sync_runtime_to_backup(&usb_root, &runtime_db_prefix);
            if let Some(rt) = runtime_db_prefix.parent() {
                let _ = fs::remove_dir_all(rt);
            }
            std::process::exit(0);
        })
        .map_err(|e| format!("ctrlc handler: {e}"))?;
    }

    println!("Sincronizando mensajes pendientes...");
    simplex_pty_send(&sp, &format!("/tail @{} 50", peer_alias));
    println!();

    // Auto-sync loop: receive without sending.
    poll_tail_loop(sp_h.clone(), peer_alias.to_string());

    loop {
        print!("mensaje> ");
        io::stdout()
            .flush()
            .map_err(|e| format!("stdout flush: {e}"))?;
        let mut line = String::new();
        io::stdin()
            .read_line(&mut line)
            .map_err(|e| format!("stdin read: {e}"))?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "/quit" {
            println!("Saliendo.");
            sp.running.store(false, Ordering::Relaxed);
            simplex_pty_send(&sp, "/quit");
            let _ = sync_runtime_to_backup(&usb_root, &sp.runtime_db_prefix);
            if let Some(rt) = sp.runtime_db_prefix.parent() {
                let _ = fs::remove_dir_all(rt);
            }
            break;
        }
        if line == "/help" {
            println!("Destino fijo: {peer_alias}");
            println!("Escribi solo el mensaje, sin alias.");
            println!("Comandos: /sync, /help, /quit");
            continue;
        }
        if line == "/sync" {
            simplex_pty_send(&sp, &format!("/tail @{} 50", peer_alias));
            continue;
        }
        let cmd = format!("@{} {}", peer_alias, line);
        simplex_pty_send(&sp, &cmd);
        println!("{}", format_chat_line(&label, line));
        schedule_delete_sent_message(
            sp_h.clone(),
            peer_alias.to_string(),
            line.to_string(),
        );
    }

    Ok(())
}

fn cmd_simplex_check(simplex_bin: &str) -> Result<(), String> {
    let output = Command::new(simplex_bin)
        .arg("--version")
        .output()
        .map_err(|e| format!("failed to run simplex binary: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("simplex --version failed: {}", stderr.trim()));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    println!("SimpleX OK: {}", stdout.trim());
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        if let Err(e) = interactive_ui() {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }

    let cmd = args[1].as_str();
    let result = match cmd {
        "init" if args.len() == 5 => {
            let usb_root = match parse_path(&args[2]) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(2);
                }
            };
            cmd_init(&usb_root, &args[3], &args[4])
        }
        "unlock" if args.len() == 4 => {
            let usb_root = match parse_path(&args[2]) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(2);
                }
            };
            cmd_unlock(&usb_root, &args[3])
        }
        "simplex-check" if args.len() == 3 => cmd_simplex_check(&args[2]),
        _ => {
            usage();
            std::process::exit(2);
        }
    };

    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
