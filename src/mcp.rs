//! ThreadCreator MCP Bridge & AI Client Connector (Claude Code, Codex, Antigravity).
//! The server id and ~/.threadtrack keep the app's former name so connected clients keep working.
//!
//! - Starts a local authenticated TCP bridge on 127.0.0.1:37210.
//! - Writes connection metadata to ~/.threadtrack/bridge.json and embeds the zero-dependency
//!   Node.js stdio MCP server into ~/.threadtrack/mcp/threadtrack_mcp.mjs.
//! - One-click connects / disconnects Claude Code, Codex, and Antigravity.

use crate::storage::atomic_write;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use rune::Waker;

pub const PORT: u16 = 37210;
pub const SERVER_NAME: &str = "threadtrack";

const MCP_SERVER_SRC: &str = include_str!("../mcp/threadtrack_mcp.mjs");
const MCP_SKILL_SRC: &str = include_str!("../mcp/SKILL.md");

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct McpClientStatus {
    pub key: String,
    pub name: String,
    pub found: bool,
    pub connected: bool,
    pub skill: bool,
    pub config_path: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct McpSession {
    pub id: String,
    pub client: String,
    pub cwd: String,
    pub last_seen_ms: u64,
    pub calls: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct McpStatePayload {
    pub port: u16,
    pub running: bool,
    pub server_script: String,
    pub bridge_config: String,
    pub node_found: bool,
    pub node_path: String,
    pub clients: Vec<McpClientStatus>,
    pub sessions: Vec<McpSession>,
}

#[derive(Clone, Debug)]
pub struct McpIncoming {
    pub id: u64,
    pub op: String,
    pub args: Value,
    pub client: String,
}

type PendingSlot = Arc<(Mutex<Option<Result<Value, String>>>, Condvar)>;

/// Opens once the editor listens for `mcp:request`. The port is up earlier than the editor,
/// and an event sent before that would be lost.
#[derive(Default)]
struct ReadyGate {
    ready: Mutex<bool>,
    cv: Condvar,
}

impl ReadyGate {
    fn set(&self, ready: bool) {
        *self.ready.lock().unwrap() = ready;
        self.cv.notify_all();
    }

    /// Waits until the gate is open; false when it is still closed after `timeout`.
    fn wait(&self, timeout: Duration) -> bool {
        let guard = self.ready.lock().unwrap();
        let (guard, _) = self.cv.wait_timeout_while(guard, timeout, |ready| !*ready).unwrap();
        *guard
    }
}

pub struct McpBridge {
    pub token: String,
    pub server_script: PathBuf,
    pub bridge_config: PathBuf,
    pub running: Mutex<bool>,
    ui_ready: ReadyGate,
    next_id: AtomicU64,
    pending: Mutex<HashMap<u64, PendingSlot>>,
    inbox: Mutex<VecDeque<McpIncoming>>,
    waker: Mutex<Option<Waker>>,
    sessions: Mutex<HashMap<String, McpSession>>,
    sessions_dirty: Mutex<bool>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn home_dir() -> PathBuf {
    std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

pub fn threadtrack_home() -> PathBuf {
    home_dir().join(".threadtrack")
}

#[cfg(windows)]
fn quiet(cmd: &mut std::process::Command) -> &mut std::process::Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000)
}

#[cfg(not(windows))]
fn quiet(cmd: &mut std::process::Command) -> &mut std::process::Command {
    cmd
}

pub fn find_exe(name: &str) -> Option<PathBuf> {
    let exts = if cfg!(windows) {
        vec![".exe", ".cmd", ""]
    } else {
        vec![""]
    };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    let h = home_dir();
    dirs.push(h.join(".local").join("bin"));
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(
            PathBuf::from(&local)
                .join("Programs")
                .join("OpenAI")
                .join("Codex")
                .join("bin"),
        );
    }
    dirs.push(PathBuf::from(r"C:\Program Files\nodejs"));
    for d in dirs {
        for ext in &exts {
            let p = d.join(format!("{name}{ext}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn generate_token() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut out = String::with_capacity(48);
    for i in 0..3u64 {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(now_ms());
        h.write_u32(std::process::id());
        h.write_u64(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

impl McpBridge {
    pub fn init() -> Arc<Self> {
        let base = threadtrack_home();
        let mcp_dir = base.join("mcp");
        let _ = std::fs::create_dir_all(&mcp_dir);

        let server_script = mcp_dir.join("threadtrack_mcp.mjs");
        let _ = atomic_write(&server_script, MCP_SERVER_SRC.as_bytes());

        let bridge_config = base.join("bridge.json");
        let existing_token = std::fs::read_to_string(&bridge_config)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v["token"].as_str().map(String::from))
            .filter(|t| t.len() >= 32);

        let token = existing_token.unwrap_or_else(generate_token);
        let exe = std::env::current_exe()
            .ok()
            .map(|p| p.to_string_lossy().to_string());

        let cfg = serde_json::to_string_pretty(&json!({
            "port": PORT,
            "token": token,
            "exe": exe,
            "version": env!("CARGO_PKG_VERSION"),
            "mcpServer": server_script.to_string_lossy(),
            "started": now_ms(),
        }))
        .unwrap_or_default();
        let _ = atomic_write(&bridge_config, cfg.as_bytes());

        // Keep already-installed skills in sync
        for key in ["claude", "codex", "antigravity"] {
            let sp = skill_path(key);
            if sp.is_file() {
                let _ = atomic_write(&sp, MCP_SKILL_SRC.as_bytes());
            }
        }

        Arc::new(Self {
            token,
            server_script,
            bridge_config,
            running: Mutex::new(false),
            ui_ready: ReadyGate::default(),
            next_id: AtomicU64::new(1),
            pending: Mutex::new(HashMap::new()),
            inbox: Mutex::new(VecDeque::new()),
            waker: Mutex::new(None),
            sessions: Mutex::new(HashMap::new()),
            sessions_dirty: Mutex::new(false),
        })
    }

    pub fn attach_waker(&self, waker: Waker) {
        *self.waker.lock().unwrap() = Some(waker);
    }

    fn wake_ui(&self) {
        if let Some(w) = self.waker.lock().unwrap().as_ref() {
            w();
        }
    }

    pub fn drain_inbox(&self) -> Vec<McpIncoming> {
        let mut q = self.inbox.lock().unwrap();
        q.drain(..).collect()
    }

    pub fn take_sessions_dirty(&self) -> bool {
        let mut d = self.sessions_dirty.lock().unwrap();
        let was = *d;
        *d = false;
        was
    }

    pub fn start(self: &Arc<Self>) {
        let bridge = Arc::clone(self);
        std::thread::spawn(move || {
            let listener = loop {
                match TcpListener::bind(("127.0.0.1", PORT)) {
                    Ok(l) => {
                        *bridge.running.lock().unwrap() = true;
                        bridge.wake_ui();
                        break l;
                    }
                    Err(_) => std::thread::sleep(Duration::from_secs(3)),
                }
            };
            for conn in listener.incoming().flatten() {
                let bridge_c = Arc::clone(&bridge);
                std::thread::spawn(move || bridge_c.handle_connection(conn));
            }
        });
    }

    pub fn set_ui_ready(&self, ready: bool) {
        self.ui_ready.set(ready);
    }

    pub fn complete(&self, id: u64, res: Result<Value, String>) {
        let slot = self.pending.lock().unwrap().remove(&id);
        if let Some(slot) = slot {
            let (lock, cv) = &*slot;
            *lock.lock().unwrap() = Some(res);
            cv.notify_all();
        }
    }

    pub fn sessions_list(&self) -> Vec<McpSession> {
        let cutoff = now_ms().saturating_sub(30 * 60 * 1000);
        let mut map = self.sessions.lock().unwrap();
        map.retain(|_, s| s.last_seen_ms >= cutoff);
        let mut list: Vec<McpSession> = map.values().cloned().collect();
        list.sort_by(|a, b| b.last_seen_ms.cmp(&a.last_seen_ms));
        list
    }

    pub fn state_payload(&self) -> McpStatePayload {
        let node = find_exe("node");
        McpStatePayload {
            port: PORT,
            running: *self.running.lock().unwrap(),
            server_script: self.server_script.to_string_lossy().to_string(),
            bridge_config: self.bridge_config.to_string_lossy().to_string(),
            node_found: node.is_some(),
            node_path: node
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            clients: list_clients(),
            sessions: self.sessions_list(),
        }
    }

    fn touch_session(&self, id: &str, client: &str, cwd: &str, count_call: bool) {
        if id.is_empty() {
            return;
        }
        let now = now_ms();
        let mut map = self.sessions.lock().unwrap();
        let entry = map.entry(id.to_string()).or_insert_with(|| McpSession {
            id: id.to_string(),
            client: client.to_string(),
            cwd: cwd.to_string(),
            last_seen_ms: now,
            calls: 0,
        });
        if !client.is_empty() {
            entry.client = client.to_string();
        }
        if !cwd.is_empty() {
            entry.cwd = cwd.to_string();
        }
        entry.last_seen_ms = now;
        if count_call {
            entry.calls += 1;
        }
        drop(map);
        *self.sessions_dirty.lock().unwrap() = true;
        self.wake_ui();
    }

    fn dispatch_to_ui(
        &self,
        op: &str,
        args: Value,
        client: &str,
    ) -> Result<Value, String> {
        // Together with the wait for the reply this stays under the 45 s of the MCP script.
        if !self.ui_ready.wait(Duration::from_secs(8)) {
            return Err("ThreadCreator is still starting, retry in a second.".into());
        }

        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let slot: PendingSlot = Arc::new((Mutex::new(None), Condvar::new()));
        self.pending
            .lock()
            .unwrap()
            .insert(id, Arc::clone(&slot));

        self.inbox.lock().unwrap().push_back(McpIncoming {
            id,
            op: op.to_string(),
            args,
            client: client.to_string(),
        });
        self.wake_ui();

        let (lock, cv) = &*slot;
        let mut guard = lock.lock().unwrap();
        let timeout = Duration::from_secs(35);
        while guard.is_none() {
            let (g, wait_res) = cv.wait_timeout(guard, timeout).unwrap();
            guard = g;
            if wait_res.timed_out() {
                self.pending.lock().unwrap().remove(&id);
                return Err("ThreadCreator UI did not reply in time.".into());
            }
        }
        guard.take().unwrap()
    }

    fn handle_connection(&self, mut conn: TcpStream) {
        let _ = conn.set_read_timeout(Some(Duration::from_secs(15)));
        let _ = conn.set_write_timeout(Some(Duration::from_secs(15)));
        let Ok(cloned) = conn.try_clone() else { return };
        let mut reader = BufReader::new(cloned);
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
            return;
        }

        let reply = match serde_json::from_str::<Value>(line.trim()) {
            Err(e) => json!({ "ok": false, "error": format!("Malformed JSON: {e}") }),
            Ok(req) => {
                if req["token"].as_str() != Some(self.token.as_str()) {
                    json!({ "ok": false, "error": "Invalid ThreadCreator bridge token. Restart ThreadCreator." })
                } else {
                    let session = req["session"].as_str().unwrap_or("");
                    let client = req["client"].as_str().unwrap_or("MCP Client");
                    let cwd = req["cwd"].as_str().unwrap_or("");
                    let op = req["op"].as_str().unwrap_or("");
                    let args = req.get("args").cloned().unwrap_or_else(|| json!({}));

                    self.touch_session(session, client, cwd, op != "hello");

                    if op == "hello" {
                        json!({
                            "ok": true,
                            "result": {
                                "app": "ThreadCreator",
                                "version": env!("CARGO_PKG_VERSION"),
                                "port": PORT,
                            }
                        })
                    } else {
                        match self.dispatch_to_ui(op, args, client) {
                            Ok(val) => json!({ "ok": true, "result": val }),
                            Err(e) => json!({ "ok": false, "error": e }),
                        }
                    }
                }
            }
        };

        let _ = conn.write_all((reply.to_string() + "\n").as_bytes());
    }
}

/* ---- AI client detection & one-click connect (Claude Code, Codex, Antigravity) ---- */

fn skill_path(key: &str) -> PathBuf {
    let h = home_dir();
    match key {
        "claude" => h.join(".claude").join("skills").join(SERVER_NAME).join("SKILL.md"),
        "codex" => h.join(".codex").join("skills").join(SERVER_NAME).join("SKILL.md"),
        "antigravity" => h
            .join(".gemini")
            .join("config")
            .join("skills")
            .join(SERVER_NAME)
            .join("SKILL.md"),
        _ => h.join(".threadtrack").join("SKILL.md"),
    }
}

fn claude_cfg_path() -> PathBuf {
    home_dir().join(".claude.json")
}

fn codex_cfg_path() -> PathBuf {
    home_dir().join(".codex").join("config.toml")
}

fn antigravity_cfg_path() -> PathBuf {
    home_dir().join(".gemini").join("config").join("mcp_config.json")
}

fn has_json_mcp_entry(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.get("mcpServers").and_then(|m| m.get(SERVER_NAME)).cloned())
        .is_some()
}

pub fn list_clients() -> Vec<McpClientStatus> {
    let h = home_dir();
    let claude_path = claude_cfg_path();
    let codex_path = codex_cfg_path();
    let agy_path = antigravity_cfg_path();

    let claude_on = has_json_mcp_entry(&claude_path);
    let codex_on = std::fs::read_to_string(&codex_path)
        .map(|s| {
            s.contains(&format!("[mcp_servers.{SERVER_NAME}]"))
                || s.contains(&format!("[mcp_servers.\"{SERVER_NAME}\"]"))
        })
        .unwrap_or(false);
    let agy_on = has_json_mcp_entry(&agy_path);
    let agy_found = h.join(".gemini").join("antigravity").is_dir()
        || h.join(".gemini").join("config").is_dir();

    vec![
        McpClientStatus {
            key: "claude".into(),
            name: "Claude Code".into(),
            found: find_exe("claude").is_some() || claude_path.is_file(),
            connected: claude_on,
            skill: skill_path("claude").is_file(),
            config_path: claude_path.to_string_lossy().to_string(),
        },
        McpClientStatus {
            key: "codex".into(),
            name: "Codex".into(),
            found: find_exe("codex").is_some() || codex_path.is_file(),
            connected: codex_on,
            skill: skill_path("codex").is_file(),
            config_path: codex_path.to_string_lossy().to_string(),
        },
        McpClientStatus {
            key: "antigravity".into(),
            name: "Antigravity".into(),
            found: agy_found,
            connected: agy_on,
            skill: skill_path("antigravity").is_file(),
            config_path: agy_path.to_string_lossy().to_string(),
        },
    ]
}

fn run_cli(exe: &Path, args: &[&str]) -> Result<String, String> {
    let out = quiet(&mut std::process::Command::new(exe))
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    let combined =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    if out.status.success() {
        Ok(combined)
    } else {
        Err(combined.trim().chars().take(500).collect())
    }
}

pub fn merge_json_mcp_config(
    existing_raw: Option<&str>,
    node_path: &str,
    server_path: &str,
    enable: bool,
) -> Result<String, String> {
    let mut root: Value = match existing_raw {
        Some(raw) if !raw.trim().is_empty() => {
            serde_json::from_str(raw).map_err(|e| format!("Invalid existing JSON config: {e}"))?
        }
        _ => json!({}),
    };
    let obj = root
        .as_object_mut()
        .ok_or_else(|| "MCP config root must be a JSON object".to_string())?;

    if enable {
        let servers = obj
            .entry("mcpServers")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(|| "'mcpServers' must be an object".to_string())?;
        servers.insert(
            SERVER_NAME.to_string(),
            json!({
                "command": node_path,
                "args": [server_path],
            }),
        );
    } else if let Some(servers) = obj.get_mut("mcpServers").and_then(|v| v.as_object_mut()) {
        servers.remove(SERVER_NAME);
    }

    serde_json::to_string_pretty(&root).map_err(|e| format!("Failed to serialize MCP config: {e}"))
}

pub fn connect_client(bridge: &McpBridge, key: &str, enable: bool) -> Result<McpStatePayload, String> {
    // Always ensure the embedded MCP script is up to date on disk
    let _ = atomic_write(&bridge.server_script, MCP_SERVER_SRC.as_bytes());
    let server_s = bridge.server_script.to_string_lossy().to_string();

    if enable {
        let node = find_exe("node")
            .ok_or_else(|| "Node.js was not found on this machine. Install Node.js first.".to_string())?;
        let node_s = node.to_string_lossy().to_string();

        match key {
            "claude" => {
                if let Some(exe) = find_exe("claude") {
                    let _ = run_cli(&exe, &["mcp", "remove", "-s", "user", SERVER_NAME]);
                    run_cli(
                        &exe,
                        &["mcp", "add", "-s", "user", SERVER_NAME, "--", &node_s, &server_s],
                    )?;
                } else {
                    let path = claude_cfg_path();
                    let existing = std::fs::read_to_string(&path).ok();
                    let next = merge_json_mcp_config(existing.as_deref(), &node_s, &server_s, true)?;
                    atomic_write(&path, next.as_bytes())?;
                }
            }
            "codex" => {
                let exe = find_exe("codex")
                    .ok_or_else(|| "Codex CLI (codex) was not found on this computer.".to_string())?;
                let _ = run_cli(&exe, &["mcp", "remove", SERVER_NAME]);
                run_cli(&exe, &["mcp", "add", SERVER_NAME, "--", &node_s, &server_s])?;
            }
            "antigravity" => {
                let path = antigravity_cfg_path();
                let existing = std::fs::read_to_string(&path).ok();
                let next = merge_json_mcp_config(existing.as_deref(), &node_s, &server_s, true)?;
                atomic_write(&path, next.as_bytes())?;
            }
            _ => return Err(format!("Unknown MCP client: {key}")),
        }

        let sp = skill_path(key);
        atomic_write(&sp, MCP_SKILL_SRC.as_bytes())?;
    } else {
        match key {
            "claude" => {
                if let Some(exe) = find_exe("claude") {
                    let _ = run_cli(&exe, &["mcp", "remove", "-s", "user", SERVER_NAME]);
                } else {
                    let path = claude_cfg_path();
                    if let Ok(existing) = std::fs::read_to_string(&path) {
                        let next = merge_json_mcp_config(Some(&existing), "", "", false)?;
                        atomic_write(&path, next.as_bytes())?;
                    }
                }
            }
            "codex" => {
                let exe = find_exe("codex")
                    .ok_or_else(|| "Codex CLI (codex) was not found on this computer.".to_string())?;
                let _ = run_cli(&exe, &["mcp", "remove", SERVER_NAME]);
            }
            "antigravity" => {
                let path = antigravity_cfg_path();
                if let Ok(existing) = std::fs::read_to_string(&path) {
                    let next = merge_json_mcp_config(Some(&existing), "", "", false)?;
                    atomic_write(&path, next.as_bytes())?;
                }
            }
            _ => return Err(format!("Unknown MCP client: {key}")),
        }

        let sp = skill_path(key);
        if sp.is_file() {
            if let Some(dir) = sp.parent() {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }

    Ok(bridge.state_payload())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_wait_for_the_editor_to_listen() {
        let gate = Arc::new(ReadyGate::default());
        assert!(!gate.wait(Duration::from_millis(20)), "closed at the start");

        let opener = Arc::clone(&gate);
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            opener.set(true);
        });
        assert!(gate.wait(Duration::from_secs(5)), "opens for whoever waits already");
        t.join().unwrap();
        assert!(gate.wait(Duration::ZERO), "stays open");

        gate.set(false);
        assert!(!gate.wait(Duration::ZERO), "closed again while the page reloads");
    }

    #[test]
    fn merges_and_removes_antigravity_mcp_preserving_existing() {
        let initial = r#"{
            "mcpServers": {
                "existing-server": {
                    "command": "npx",
                    "args": ["-y", "demo"]
                }
            }
        }"#;
        let added = merge_json_mcp_config(Some(initial), "node", "C:/mcp/server.mjs", true)
            .expect("merge add");
        let parsed: Value = serde_json::from_str(&added).unwrap();
        assert!(parsed["mcpServers"]["existing-server"].is_object());
        assert_eq!(parsed["mcpServers"]["threadtrack"]["command"], "node");
        assert_eq!(
            parsed["mcpServers"]["threadtrack"]["args"][0],
            "C:/mcp/server.mjs"
        );

        let removed = merge_json_mcp_config(Some(&added), "", "", false).expect("merge remove");
        let parsed2: Value = serde_json::from_str(&removed).unwrap();
        assert!(parsed2["mcpServers"]["existing-server"].is_object());
        assert!(parsed2["mcpServers"].get("threadtrack").is_none());
    }
}
