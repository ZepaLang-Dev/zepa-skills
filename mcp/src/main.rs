//! zepa-mcp — MCP server for the Zepa language (stdio transport).
//!
//! Eight check/read tools plus `zepa_run` (V1.1): inline source only,
//! executed by the real CLI under `ZEPA_UNTRUSTED=1` + `ZEPA_OFFLINE=1`
//! in a fresh temp dir with a scrubbed environment and a hard timeout.
//! On Unix the run child gets its own session/process group
//! (`setsid`), so a timeout kills the whole group (`killpg`), not
//! just the CLI leader, and group members left behind after a normal
//! exit are killed too. That is the Zepa runtime's capability gate
//! (filesystem/network denied), NOT an OS sandbox — the child still
//! runs as the same user and could `setsid` itself out of the group.
//! Relative tool paths are resolved component by component with
//! symlink canonicalization, so a symlink inside the working
//! directory cannot smuggle a relative path outside it.
//! Protocol: newline-delimited JSON-RPC 2.0 on stdin/stdout, with a
//! hard cap on request-line size (oversize lines are drained and
//! rejected, never buffered whole).
//! Stdout carries protocol messages only; all logs go to stderr.
//! Supports MCP 2026-07-28 `server/discover` (stateless) and the
//! legacy `initialize` handshake for older clients.
//!
//! Env:
//!   ZEPA_BIN               path to the zepa CLI (default: `zepa` on PATH)
//!   ZEPA_MCP_TIMEOUT_MS    CLI subprocess timeout (default 15000)
//!   ZEPA_REGISTRY_INDEX    path to a registry index.json file override
//!   ZEPA_REGISTRY_URL      fetch registry index from this URL (via curl,
//!                          falls back to the bundled snapshot on failure)

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const SERVER_NAME: &str = "zepa-mcp";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");
const ZEPA_DOCS_VERSION: &str = "2.15.0";
const PROTOCOL_VERSIONS: [&str; 3] = ["2026-07-28", "2025-11-25", "2025-06-18"];
const MAX_OUTPUT_BYTES: usize = 64 * 1024;
/// Cap on one newline-delimited request. The largest legitimate
/// request is a `zepa_run` at the source cap below; even fully
/// `\uXXXX`-escaped that stays well under 2 MiB, so 4 MiB leaves
/// generous headroom while bounding memory on a hostile/buggy line.
const MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;
const RUN_DEFAULT_TIMEOUT_MS: u64 = 5_000;
const RUN_MAX_TIMEOUT_MS: u64 = 10_000;
const RUN_MAX_SOURCE_BYTES: usize = 256 * 1024;
const DOCS_JSON: &str = include_str!("../data/docs.json");
const EXAMPLES_JSON: &str = include_str!("../data/examples.json");
const REGISTRY_JSON: &str = include_str!("../data/registry-index.json");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{SERVER_NAME} {SERVER_VERSION} (Zepa docs snapshot v{ZEPA_DOCS_VERSION})");
        return;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        eprintln!(
            "{SERVER_NAME} {SERVER_VERSION} — MCP server for Zepa (stdio; check tools + untrusted-mode zepa_run)\n\
             Usage: zepa-mcp            # serve MCP over stdin/stdout\n\
             Env: ZEPA_BIN, ZEPA_MCP_TIMEOUT_MS, ZEPA_REGISTRY_INDEX, ZEPA_REGISTRY_URL"
        );
        return;
    }
    eprintln!("[{SERVER_NAME}] serving MCP over stdio (9 tools; zepa_run is untrusted-mode, not an OS sandbox)");
    let stdin = std::io::stdin();
    let mut reader = BufReader::new(stdin.lock());
    let mut stdout = std::io::stdout().lock();
    loop {
        let line = match read_request_line(&mut reader) {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(e) => {
                eprintln!("[{SERVER_NAME}] stdin error: {e}");
                break;
            }
        };
        let response = match line {
            RequestLine::TooLarge => Some(error_response(
                Value::Null,
                -32600,
                &format!("Invalid Request: request line exceeds {MAX_REQUEST_BYTES} bytes"),
            )),
            RequestLine::Line(bytes) => {
                if bytes.iter().all(|b| b.is_ascii_whitespace()) {
                    continue;
                }
                // Invalid UTF-8 is a parse error for that line, not a
                // reason to kill the server (BufRead::lines would
                // surface it as an I/O error and end the session).
                match std::str::from_utf8(&bytes) {
                    Err(e) => Some(error_response(
                        Value::Null,
                        -32700,
                        &format!("Parse error: invalid UTF-8: {e}"),
                    )),
                    Ok(text) => match serde_json::from_str::<Value>(text) {
                        Ok(req) => handle_request(&req),
                        Err(e) => Some(error_response(
                            Value::Null,
                            -32700,
                            &format!("Parse error: {e}"),
                        )),
                    },
                }
            }
        };
        if let Some(resp) = response {
            let mut out = resp.to_string();
            out.push('\n');
            if stdout.write_all(out.as_bytes()).is_err() || stdout.flush().is_err() {
                break;
            }
        }
    }
}

enum RequestLine {
    Line(Vec<u8>),
    TooLarge,
}

/// Read one newline-delimited request, buffering at most
/// `MAX_REQUEST_BYTES` (+1 for the newline). An oversize line is
/// drained to its newline in bounded chunks and reported as
/// `TooLarge`, so the stream stays in sync for the next request
/// instead of the whole line being allocated first.
fn read_request_line<R: BufRead>(reader: &mut R) -> std::io::Result<Option<RequestLine>> {
    let mut buf = Vec::new();
    let n = reader
        .by_ref()
        .take((MAX_REQUEST_BYTES + 1) as u64)
        .read_until(b'\n', &mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if buf.len() > MAX_REQUEST_BYTES && buf.last() != Some(&b'\n') {
        // Oversize and not yet at the newline: drain the rest.
        let mut chunk = Vec::new();
        loop {
            chunk.clear();
            let m = reader
                .by_ref()
                .take(64 * 1024)
                .read_until(b'\n', &mut chunk)?;
            if m == 0 || chunk.last() == Some(&b'\n') {
                break;
            }
        }
        return Ok(Some(RequestLine::TooLarge));
    }
    if buf.last() == Some(&b'\n') {
        buf.pop();
        if buf.last() == Some(&b'\r') {
            buf.pop();
        }
    }
    // A line of exactly MAX_REQUEST_BYTES content bytes arrives as
    // MAX+1 with its newline and is allowed; anything longer was
    // caught above (its first MAX+1 bytes contain no newline).
    Ok(Some(RequestLine::Line(buf)))
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}
fn ok_response(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn server_info() -> Value {
    json!({"name": SERVER_NAME, "version": SERVER_VERSION,
           "title": "Zepa MCP (check tools, untrusted-mode run, offline docs/examples, registry search)"})
}
fn capabilities() -> Value {
    json!({"tools": {"listChanged": false},
           "resources": {"listChanged": false, "subscribe": false},
           "prompts": {"listChanged": false}})
}
const INSTRUCTIONS: &str = "Zepa language tools. Never invent Zepa syntax, builtins, or packages — \
search docs/packages/examples first, then verify code with zepa_check. zepa_run executes inline \
source only (no file path) under the runtime's untrusted mode: filesystem and network access are \
denied, with a hard timeout and capped output; it is not an OS sandbox. \
Bundled docs describe Zepa v2.15.0; http_serve is v2.15+, not in v2.14.";

fn handle_request(req: &Value) -> Option<Value> {
    // Malformed JSON-RPC shapes get -32600, not a silent drop:
    // a non-object (array/scalar; batch arrays are not supported)
    // or an object carrying an id but no method. The exceptions are
    // notifications (no id — never answered, even unknown ones) and
    // client responses (id + result/error, no method — this server
    // sends no requests, but ignoring them is still correct).
    if !req.is_object() {
        return Some(error_response(
            Value::Null,
            -32600,
            "Invalid Request: expected a JSON-RPC object",
        ));
    }
    let id = req.get("id").cloned();
    let Some(method) = req.get("method").and_then(Value::as_str) else {
        return match id {
            Some(id) if req.get("result").is_none() && req.get("error").is_none() => Some(
                error_response(id, -32600, "Invalid Request: missing method"),
            ),
            _ => None,
        };
    };
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
    // Notifications (no id) never get a response.
    let id = id?;
    let result = match method {
        "server/discover" => ok_response(
            id,
            json!({
                "supportedVersions": PROTOCOL_VERSIONS,
                "capabilities": capabilities(),
                "serverInfo": server_info(),
                "instructions": INSTRUCTIONS,
                "ttlMs": 3600000, "cacheScope": "public"
            }),
        ),
        "initialize" => {
            let requested = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("");
            let version = if PROTOCOL_VERSIONS.contains(&requested) {
                requested
            } else {
                "2025-06-18"
            };
            ok_response(
                id,
                json!({
                    "protocolVersion": version,
                    "capabilities": capabilities(),
                    "serverInfo": server_info(),
                    "instructions": INSTRUCTIONS
                }),
            )
        }
        "ping" => ok_response(id, json!({})),
        "tools/list" => ok_response(
            id,
            json!({"tools": tool_definitions(), "ttlMs": 3600000, "cacheScope": "public"}),
        ),
        "tools/call" => match call_tool(&params) {
            Ok(r) => ok_response(id, r),
            Err((code, msg)) => error_response(id, code, &msg),
        },
        "resources/list" => ok_response(
            id,
            json!({"resources": resource_definitions(), "ttlMs": 3600000, "cacheScope": "public"}),
        ),
        "resources/templates/list" => ok_response(
            id,
            json!({"resourceTemplates": [
            {"uriTemplate": "zepa://docs/{id}", "name": "Zepa doc page", "mimeType": "text/plain"},
            {"uriTemplate": "zepa://examples/{name}", "name": "Verified Zepa example", "mimeType": "text/plain"}
        ], "ttlMs": 3600000, "cacheScope": "public"}),
        ),
        "resources/read" => match read_resource(&params) {
            Ok(r) => ok_response(id, r),
            Err((code, msg)) => error_response(id, code, &msg),
        },
        "prompts/list" => ok_response(
            id,
            json!({"prompts": prompt_definitions(), "ttlMs": 3600000, "cacheScope": "public"}),
        ),
        "prompts/get" => match get_prompt(&params) {
            Ok(r) => ok_response(id, r),
            Err((code, msg)) => error_response(id, code, &msg),
        },
        _ => error_response(id, -32601, &format!("Method not found: {method}")),
    };
    Some(result)
}

// ---------------------------------------------------------------- tools

/// MCP tool annotations (hints only — clients must not treat them as
/// a security guarantee). All four hints are spelled out on every
/// tool so clients never fall back to the spec defaults
/// (read-only/idempotent default false, destructive/open-world true).
///
/// Honest values per tool:
/// - doctor/check/fmt-check/lint: local CLI reads only, no writes,
///   no network -> read-only, closed world.
/// - search-packages/package-info: read-only, but open world —
///   when ZEPA_REGISTRY_URL is set they fetch the index over the
///   network (bundled snapshot otherwise).
/// - docs-search/example: bundled snapshot only -> read-only,
///   closed world.
/// - zepa_run: NOT read-only (it executes caller-supplied code and
///   creates/removes a temp dir), but not destructive and
///   idempotent in effect: filesystem/network are denied by the
///   untrusted-mode gate, the temp dir is always removed, and no
///   state persists between calls, so a repeat call has no
///   additional effect on the environment. Closed world for the
///   same reason (network denied). The gate is not an OS sandbox,
///   which the tool description states.
fn tool_annotations(
    read_only: bool,
    destructive: bool,
    idempotent: bool,
    open_world: bool,
) -> Value {
    json!({
        "readOnlyHint": read_only,
        "destructiveHint": destructive,
        "idempotentHint": idempotent,
        "openWorldHint": open_world
    })
}

fn tool_definitions() -> Value {
    let path_prop = |desc: &str| json!({"type": "string", "description": desc});
    // (read_only, destructive, idempotent, open_world) — see
    // tool_annotations for the reasoning behind each triple.
    let read_only_closed = || tool_annotations(true, false, true, false);
    let read_only_open = || tool_annotations(true, false, true, true);
    json!([
        {"name": "zepa_doctor", "description": "Check installed Zepa version/platform and project health (wraps `zepa doctor --json`). Call first to learn the installed version.",
         "annotations": read_only_closed(),
         "inputSchema": {"type": "object", "properties": {"path": path_prop("Project directory (default: current directory)")}}},
        {"name": "zepa_check", "description": "Type-check a .zp file or project directory (wraps `zepa check --json`). Returns structured diagnostics. Run after every edit; never claim code is fixed without a green check.",
         "annotations": read_only_closed(),
         "inputSchema": {"type": "object", "properties": {"path": path_prop("Path to .zp file or project directory")}, "required": ["path"]}},
        {"name": "zepa_fmt_check", "description": "Check formatting without modifying the file (wraps `zepa fmt --check --json`).",
         "annotations": read_only_closed(),
         "inputSchema": {"type": "object", "properties": {"path": path_prop("Path to .zp file")}, "required": ["path"]}},
        {"name": "zepa_lint", "description": "Style lint a .zp file (wraps `zepa lint --json`): tabs, trailing whitespace, long lines.",
         "annotations": read_only_closed(),
         "inputSchema": {"type": "object", "properties": {"path": path_prop("Path to .zp file")}, "required": ["path"]}},
        {"name": "zepa_search_packages", "description": "Search the Zepa package registry (79 official packages) by name, description, or keyword. Only use packages found here — never invent one.",
         "annotations": read_only_open(),
         "inputSchema": {"type": "object", "properties": {"query": {"type": "string"}, "limit": {"type": "integer", "minimum": 1, "maximum": 50}}, "required": ["query"]}},
        {"name": "zepa_package_info", "description": "Full registry record for one package by exact name (version, description, keywords, required Zepa version).",
         "annotations": read_only_open(),
         "inputSchema": {"type": "object", "properties": {"name": {"type": "string"}}, "required": ["name"]}},
        {"name": "zepa_docs_search", "description": "Search bundled offline Zepa docs (v2.15.0 snapshot): CLI, check/doctor/fmt/lint JSON, language basics, packages, Zepa Web limits.",
         "annotations": read_only_closed(),
         "inputSchema": {"type": "object", "properties": {"query": {"type": "string"}}, "required": ["query"]}},
        {"name": "zepa_example", "description": "Return a real example program from the Zepa repo by name (hello, collections, error-handling, modules, data, tasks). Omit name to list examples.",
         "annotations": read_only_closed(),
         "inputSchema": {"type": "object", "properties": {"name": {"type": "string"}}}},
        {"name": "zepa_run", "description": "Run inline Zepa source (no file path) with the real CLI in untrusted mode (ZEPA_UNTRUSTED=1, ZEPA_OFFLINE=1): filesystem and network access are denied by the runtime, cwd is a fresh temp dir, environment is scrubbed, hard timeout (default 5000ms, max 10000ms; on Unix the child runs in its own process group and the whole group is killed on timeout), stdout/stderr capped at 64KB. This is the runtime capability gate, not an OS sandbox. Use to verify program behavior after zepa_check is green.",
         "annotations": tool_annotations(false, false, true, false),
         "inputSchema": {"type": "object", "properties": {
             "source": {"type": "string", "description": "Inline .zp source code to run"},
             "timeout_ms": {"type": "integer", "minimum": 1, "maximum": 10000, "description": "Hard timeout in ms (default 5000, capped at 10000)"}},
             "required": ["source"]}}
    ])
}

fn tool_result(text: String, structured: Value, is_error: bool) -> Value {
    json!({"content": [{"type": "text", "text": text}],
           "structuredContent": structured, "isError": is_error})
}
fn tool_error(message: String) -> Value {
    tool_result(
        message.clone(),
        json!({"ok": false, "error": message}),
        true,
    )
}

fn call_tool(params: &Value) -> Result<Value, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((-32602, "tools/call requires params.name".to_string()))?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let arg_str = |key: &str| args.get(key).and_then(Value::as_str).map(str::to_string);
    Ok(match name {
        "zepa_doctor" => cli_tool(&["doctor", "--json"], arg_str("path").as_deref(), true),
        "zepa_check" => match arg_str("path") {
            Some(p) => cli_tool(&["check", "--json"], Some(&p), false),
            None => tool_error("zepa_check requires arguments.path".into()),
        },
        "zepa_fmt_check" => match arg_str("path") {
            Some(p) => cli_tool(&["fmt", "--check", "--json"], Some(&p), false),
            None => tool_error("zepa_fmt_check requires arguments.path".into()),
        },
        "zepa_lint" => match arg_str("path") {
            Some(p) => cli_tool(&["lint", "--json"], Some(&p), false),
            None => tool_error("zepa_lint requires arguments.path".into()),
        },
        "zepa_search_packages" => match arg_str("query") {
            Some(q) => search_packages(
                &q,
                args.get("limit")
                    .and_then(Value::as_u64)
                    .unwrap_or(20)
                    .clamp(1, 50) as usize,
            ),
            None => tool_error("zepa_search_packages requires arguments.query".into()),
        },
        "zepa_package_info" => match arg_str("name") {
            Some(n) => package_info(&n),
            None => tool_error("zepa_package_info requires arguments.name".into()),
        },
        "zepa_docs_search" => match arg_str("query") {
            Some(q) => docs_search(&q),
            None => tool_error("zepa_docs_search requires arguments.query".into()),
        },
        "zepa_example" => example(arg_str("name").as_deref()),
        "zepa_run" => zepa_run(&args),
        other => return Err((-32602, format!("Unknown tool: {other}"))),
    })
}

/// Resolve a tool path argument safely: relative paths must stay inside
/// the server's working directory; absolute paths are allowed only when
/// explicitly given as absolute.
///
/// The relative check is not purely lexical: components are walked one
/// by one and every existing component is canonicalized, so a symlink
/// inside the working directory pointing outside (`link/secret.zp`,
/// `link.zp`, even a dangling link whose target does not exist yet)
/// is rejected instead of being followed by the CLI. `..` is applied
/// to the canonicalized prefix, matching real filesystem semantics
/// (`link/../x` is a sibling of the link target, not of the link),
/// and stepping outside at any point is rejected even if a later
/// component would step back in. Non-existent trailing components
/// stay lexical — they cannot be symlinks, and the CLI reports the
/// missing file. This is a check-then-use guard, not a sandbox: a
/// symlink swapped in between resolution and the CLI opening the
/// path would still be followed.
fn resolve_path(input: &str) -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("cannot determine cwd: {e}"))?;
    resolve_path_in(input, &cwd)
}

fn resolve_path_in(input: &str, cwd: &Path) -> Result<PathBuf, String> {
    let raw = Path::new(input);
    if raw.is_absolute() {
        return Ok(raw.to_path_buf());
    }
    let base = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
    let escape = || {
        format!(
            "path '{input}' escapes the working directory; pass an explicit absolute path if that is intended"
        )
    };
    let inside = |p: &Path| p == base || p.starts_with(&base);
    let mut cur = base.clone();
    for comp in raw.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if !cur.pop() || !inside(&cur) {
                    return Err(escape());
                }
            }
            Component::Normal(name) => {
                cur.push(name);
                match std::fs::symlink_metadata(&cur) {
                    Ok(md) if md.file_type().is_symlink() => {
                        cur = resolve_symlink(&cur, &base).map_err(|_| escape())?;
                    }
                    Ok(_) => {
                        // Existing non-link: canonicalize anyway so
                        // the prefix the next component (or `..`)
                        // builds on is the real directory.
                        if let Ok(canon) = cur.canonicalize() {
                            if !inside(&canon) {
                                return Err(escape());
                            }
                            cur = canon;
                        }
                    }
                    Err(_) => {} // Does not exist: lexical only.
                }
            }
            _ => return Err(format!("unsupported path component in '{input}'")),
        }
    }
    if !inside(&cur) {
        return Err(escape());
    }
    Ok(cur)
}

/// Resolve one symlink component, requiring the target to stay inside
/// `base`. An existing target canonicalizes as a whole chain. A
/// dangling link fails canonicalization, so its target is resolved
/// lexically (through the longest existing ancestor, which may itself
/// be a symlink) — a dangling link pointing outside is still an
/// escape, since the target could be created before the CLI runs.
fn resolve_symlink(link: &Path, base: &Path) -> Result<PathBuf, ()> {
    let inside = |p: &Path| p == base || p.starts_with(base);
    if let Ok(canon) = link.canonicalize() {
        return if inside(&canon) { Ok(canon) } else { Err(()) };
    }
    let target = std::fs::read_link(link).map_err(|_| ())?;
    let joined = if target.is_absolute() {
        target
    } else {
        link.parent().ok_or(())?.join(target)
    };
    let normalized = normalize_lexical(&joined);
    let mut ancestor = normalized.as_path();
    loop {
        if let Ok(canon) = ancestor.canonicalize() {
            let rest = normalized.strip_prefix(ancestor).map_err(|_| ())?;
            let resolved = canon.join(rest);
            return if inside(&resolved) {
                Ok(resolved)
            } else {
                Err(())
            };
        }
        ancestor = ancestor.parent().ok_or(())?;
    }
}

/// Collapse `.`/`..` lexically (no filesystem access). Only used for
/// dangling-symlink targets, whose full path cannot canonicalize.
fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

struct CmdOut {
    status: Option<i32>,
    stdout: String,
    stderr: String,
    truncated: bool,
    timed_out: bool,
}

fn run_cmd(program: &str, args: &[&str], timeout: Duration) -> Result<CmdOut, String> {
    run_cmd_opts(program, args, timeout, None, None, false)
}

// Process-group control without a libc dependency: these two symbols
// are in the C library every Unix Rust target already links.
// `setsid` is called from `pre_exec` (between fork and exec) and
// `killpg` from the parent on timeout/cleanup. SIGKILL is 9 on
// Linux, macOS, and the BSDs.
#[cfg(unix)]
extern "C" {
    fn setsid() -> i32;
    fn killpg(pgrp: i32, sig: i32) -> i32;
}
#[cfg(unix)]
const SIGKILL: i32 = 9;

/// SIGKILL the child's whole process group. Only valid when the
/// child was spawned with `process_group` (its pgid is its pid after
/// `setsid`). ESRCH (group already gone) is fine and ignored. This
/// is best-effort containment, not a sandbox: a descendant that
/// calls `setsid` itself leaves the group and survives.
fn kill_process_group(child: &Child) {
    #[cfg(unix)]
    // SAFETY: killpg takes plain integers; a stale pgid yields ESRCH.
    unsafe {
        killpg(child.id() as i32, SIGKILL);
    }
    #[cfg(not(unix))]
    let _ = child;
}

/// When `envs` is Some, the child environment is scrubbed to exactly
/// those variables (plus nothing inherited). When `process_group` is
/// set (Unix only; a no-op elsewhere), the child starts a new
/// session via `setsid` in `pre_exec`, so a timeout kills the whole
/// group with `killpg` instead of only the leader — grandchildren
/// must neither outlive the call nor hold the output pipes open.
/// Group members left behind after a normal leader exit are killed
/// the same way before the reader threads are joined.
fn run_cmd_opts(
    program: &str,
    args: &[&str],
    timeout: Duration,
    cwd: Option<&Path>,
    envs: Option<&[(String, String)]>,
    process_group: bool,
) -> Result<CmdOut, String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    if let Some(envs) = envs {
        cmd.env_clear();
        for (k, v) in envs {
            cmd.env(k, v);
        }
    }
    #[cfg(unix)]
    if process_group {
        use std::os::unix::process::CommandExt;
        // SAFETY: the closure runs in the forked child before exec;
        // it only calls setsid (async-signal-safe) and, on failure,
        // reads errno — no allocation, no locks. Returning Err makes
        // spawn fail closed rather than run without a group.
        unsafe {
            cmd.pre_exec(|| {
                if setsid() == -1 {
                    Err(std::io::Error::last_os_error())
                } else {
                    Ok(())
                }
            });
        }
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("failed to start '{program}': {e}"))?;
    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let out_thread = std::thread::spawn(move || read_capped(out_pipe.as_mut()));
    let err_thread = std::thread::spawn(move || read_capped(err_pipe.as_mut()));
    let deadline = Instant::now() + timeout;
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s.code().unwrap_or(-1)),
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    if process_group {
                        kill_process_group(&child);
                    }
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                if process_group {
                    kill_process_group(&child);
                }
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("waiting for '{program}' failed: {e}"));
            }
        }
    };
    if process_group && !timed_out {
        // Leader exited on its own; kill any group members it left
        // behind. They would otherwise keep running past the call
        // and, if they inherited stdout/stderr, block the reader
        // joins below until they exit by themselves.
        kill_process_group(&child);
    }
    let (stdout, t1) = out_thread.join().unwrap_or_default();
    let (stderr, t2) = err_thread.join().unwrap_or_default();
    Ok(CmdOut {
        status,
        stdout,
        stderr,
        truncated: t1 || t2,
        timed_out,
    })
}

fn read_capped<R: Read>(pipe: Option<&mut R>) -> (String, bool) {
    let Some(pipe) = pipe else {
        return (String::new(), false);
    };
    let mut buf = Vec::new();
    let _ = pipe
        .take((MAX_OUTPUT_BYTES + 1) as u64)
        .read_to_end(&mut buf);
    let truncated = buf.len() > MAX_OUTPUT_BYTES;
    buf.truncate(MAX_OUTPUT_BYTES);
    (String::from_utf8_lossy(&buf).into_owned(), truncated)
}

fn cli_timeout() -> Duration {
    let ms = std::env::var("ZEPA_MCP_TIMEOUT_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(15_000)
        .clamp(100, 120_000);
    Duration::from_millis(ms)
}

fn cli_tool(base_args: &[&str], path: Option<&str>, path_optional: bool) -> Value {
    let resolved = match path {
        Some(p) => match resolve_path(p) {
            Ok(r) => Some(r),
            Err(e) => return tool_error(e),
        },
        None if path_optional => None,
        None => return tool_error("path argument is required".into()),
    };
    let bin = std::env::var("ZEPA_BIN").unwrap_or_else(|_| "zepa".to_string());
    let mut args: Vec<String> = base_args.iter().map(|s| s.to_string()).collect();
    if let Some(r) = &resolved {
        args.push(r.to_string_lossy().into_owned());
    }
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match run_cmd(&bin, &arg_refs, cli_timeout()) {
        Err(e) => tool_error(format!(
            "{e}. The zepa CLI was not found — install Zepa v{ZEPA_DOCS_VERSION}+ and put `zepa` on PATH, or set ZEPA_BIN to its full path."
        )),
        Ok(out) => {
            let parsed: Value = serde_json::from_str(out.stdout.trim())
                .unwrap_or_else(|_| json!({"raw_stdout": out.stdout}));
            let ok = out.status == Some(0);
            let mut text = if out.stdout.trim().is_empty() { out.stderr.clone() } else { out.stdout.clone() };
            if out.status.is_none() {
                text = format!("zepa CLI timed out after {:?} and was killed.\n{text}", cli_timeout());
            }
            if out.truncated {
                text.push_str(&format!("\n[output truncated at {MAX_OUTPUT_BYTES} bytes]"));
            }
            let structured = json!({
                "ok": ok, "exit_code": out.status, "command": format!("{bin} {}", args.join(" ")),
                "result": parsed, "stderr": out.stderr, "truncated": out.truncated
            });
            // A check that finds diagnostics (exit 1) is a successful tool
            // call with findings, not a tool error. Only timeouts are errors.
            tool_result(text, structured, out.status.is_none())
        }
    }
}

/// Fresh temp dir removed on drop, including on timeout/error paths.
struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fresh_temp_dir() -> Result<TempDir, String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for _ in 0..100 {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "zepa-mcp-run-{}-{nanos}-{n}",
            std::process::id()
        ));
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(TempDir(dir)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("cannot create temp dir: {e}")),
        }
    }
    Err("cannot create a unique temp dir".to_string())
}

/// `zepa_run`: inline source only — there is deliberately no path
/// argument, so a caller cannot point the runner at a file on disk.
/// The child runs under the runtime's untrusted capability gate
/// (filesystem/network denied), offline, cwd = fresh temp dir,
/// environment scrubbed to PATH (for CLI lookup/helpers) plus the two
/// gate variables, hard timeout kill of the whole process group
/// (Unix `setsid`/`killpg`; leader-only elsewhere), 64KB output caps.
/// This is not an OS sandbox: the child still runs as the same user.
fn zepa_run(args: &Value) -> Value {
    if args.get("path").is_some() {
        return tool_error(
            "zepa_run takes inline arguments.source only; there is no path argument".into(),
        );
    }
    let Some(source) = args.get("source").and_then(Value::as_str) else {
        return tool_error("zepa_run requires arguments.source (inline .zp code)".into());
    };
    if source.len() > RUN_MAX_SOURCE_BYTES {
        return tool_error(format!(
            "zepa_run source is {} bytes; the limit is {RUN_MAX_SOURCE_BYTES} bytes",
            source.len()
        ));
    }
    let timeout_ms = match args.get("timeout_ms") {
        None => RUN_DEFAULT_TIMEOUT_MS,
        Some(v) => match v.as_u64().or_else(|| v.as_f64().map(|f| f as u64)) {
            Some(ms) => ms.clamp(1, RUN_MAX_TIMEOUT_MS),
            None => return tool_error("zepa_run arguments.timeout_ms must be a number".into()),
        },
    };
    let dir = match fresh_temp_dir() {
        Ok(d) => d,
        Err(e) => return tool_error(e),
    };
    let file = dir.0.join("main.zp");
    if let Err(e) = std::fs::write(&file, source) {
        return tool_error(format!("cannot write temp source file: {e}"));
    }
    let bin = std::env::var("ZEPA_BIN").unwrap_or_else(|_| "zepa".to_string());
    let mut envs: Vec<(String, String)> = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        envs.push(("PATH".to_string(), path));
    }
    envs.push(("ZEPA_UNTRUSTED".to_string(), "1".to_string()));
    envs.push(("ZEPA_OFFLINE".to_string(), "1".to_string()));
    let file_arg = file.to_string_lossy().into_owned();
    let out = run_cmd_opts(
        &bin,
        &["run", &file_arg],
        Duration::from_millis(timeout_ms),
        Some(&dir.0),
        Some(&envs),
        // Own session/process group on Unix: timeout and cleanup
        // kill the whole group, not just the CLI leader.
        true,
    );
    // Temp dir (and anything the program somehow created in it) is
    // removed here, before returning, on every path.
    drop(dir);
    match out {
        Err(e) => tool_error(format!(
            "{e}. The zepa CLI was not found — install Zepa v{ZEPA_DOCS_VERSION}+ and put `zepa` on PATH, or set ZEPA_BIN to its full path."
        )),
        Ok(out) => {
            let ok = out.status == Some(0) && !out.timed_out;
            let mut text = out.stdout.clone();
            if !out.stderr.is_empty() {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&out.stderr);
            }
            if out.timed_out {
                text.push_str(&format!(
                    "\n[zepa_run timed out after {timeout_ms}ms and was killed]"
                ));
            }
            if out.truncated {
                text.push_str(&format!("\n[output truncated at {MAX_OUTPUT_BYTES} bytes]"));
            }
            let structured = json!({
                "ok": ok, "exit_code": out.status,
                "stdout": out.stdout, "stderr": out.stderr,
                "truncated": out.truncated, "timed_out": out.timed_out
            });
            // A program that errors (exit 1, e.g. untrusted-mode denial)
            // is a successful tool call with a failing program, like a
            // check with diagnostics. Only a timeout is a tool error.
            tool_result(text, structured, out.timed_out)
        }
    }
}

// ------------------------------------------------------------- registry

fn registry_index() -> (Value, String) {
    if let Ok(path) = std::env::var("ZEPA_REGISTRY_INDEX") {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(v) = serde_json::from_str(&text) {
                return (v, format!("file:{path}"));
            }
        }
        eprintln!("[{SERVER_NAME}] ZEPA_REGISTRY_INDEX unreadable, using bundled snapshot");
    }
    if let Ok(url) = std::env::var("ZEPA_REGISTRY_URL") {
        if let Ok(out) = run_cmd(
            "curl",
            &["-fsSL", "--max-time", "10", &url],
            Duration::from_secs(12),
        ) {
            if out.status == Some(0) {
                if let Ok(v) = serde_json::from_str(&out.stdout) {
                    return (v, format!("url:{url}"));
                }
            }
        }
        eprintln!("[{SERVER_NAME}] registry fetch failed (offline?), using bundled snapshot");
    }
    (
        serde_json::from_str(REGISTRY_JSON).unwrap_or_else(|_| json!({"packages": []})),
        "bundled-snapshot".to_string(),
    )
}

fn package_summary(p: &Value) -> Value {
    json!({
        "name": p.get("name"), "version": p.get("version"),
        "description": p.get("description"), "keywords": p.get("keywords"),
        "kind": p.get("kind"), "zepa": p.get("zepa"), "official": p.get("official")
    })
}

fn search_packages(query: &str, limit: usize) -> Value {
    let (index, source) = registry_index();
    let q = query.to_lowercase();
    let packages = index
        .get("packages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut hits: Vec<Value> = packages
        .iter()
        .filter(|p| {
            let hay = format!(
                "{} {} {}",
                p.get("name").and_then(Value::as_str).unwrap_or(""),
                p.get("description").and_then(Value::as_str).unwrap_or(""),
                p.get("keywords").map(|k| k.to_string()).unwrap_or_default()
            )
            .to_lowercase();
            q.split_whitespace().all(|t| hay.contains(t))
        })
        .map(package_summary)
        .collect();
    let total = hits.len();
    hits.truncate(limit);
    let text = if hits.is_empty() {
        format!("No packages match '{query}' in the registry ({source}). Do not invent a package; try a broader query.")
    } else {
        hits.iter()
            .map(|h| {
                format!(
                    "{} {} — {}",
                    h["name"].as_str().unwrap_or("?"),
                    h["version"].as_str().unwrap_or(""),
                    h["description"].as_str().unwrap_or("")
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    tool_result(
        text,
        json!({"ok": true, "source": source, "total_matches": total, "packages": hits}),
        false,
    )
}

fn package_info(name: &str) -> Value {
    let (index, source) = registry_index();
    let packages = index
        .get("packages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    match packages.iter().find(|p| p.get("name").and_then(Value::as_str) == Some(name)) {
        Some(p) => tool_result(
            serde_json::to_string_pretty(p).unwrap_or_default(),
            json!({"ok": true, "source": source, "package": p}), false),
        None => tool_error(format!(
            "Package '{name}' is not in the registry ({source}). It does not exist — do not invent it. Use zepa_search_packages to find real packages."
        )),
    }
}

// ----------------------------------------------------------------- docs

fn docs() -> Vec<Value> {
    serde_json::from_str::<Value>(DOCS_JSON)
        .ok()
        .and_then(|v| v.get("docs").and_then(Value::as_array).cloned())
        .unwrap_or_default()
}
fn examples() -> Vec<Value> {
    serde_json::from_str::<Value>(EXAMPLES_JSON)
        .ok()
        .and_then(|v| v.get("examples").and_then(Value::as_array).cloned())
        .unwrap_or_default()
}

fn docs_search(query: &str) -> Value {
    let tokens: Vec<String> = query
        .to_lowercase()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    let mut scored: Vec<(usize, Value)> = docs()
        .into_iter()
        .map(|d| {
            let title = d["title"].as_str().unwrap_or("").to_lowercase();
            let hay = format!("{} {}", title, d["body"].as_str().unwrap_or(""))
                .to_lowercase();
            // Title hits count double: generated bodies are full skill
            // sections, so a passing mention in another topic's body
            // must not outrank the topic the query actually names
            // (e.g. "check json" -> check-json, not cli).
            let score = tokens.iter().filter(|t| hay.contains(t.as_str())).count()
                + tokens.iter().filter(|t| title.contains(t.as_str())).count();
            (score, d)
        })
        .filter(|(s, _)| *s > 0)
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    if scored.is_empty() {
        // Topic list comes from the generated snapshot itself, so it
        // cannot drift from the docs actually bundled.
        let all = docs();
        let topics: Vec<&str> = all.iter().filter_map(|d| d["id"].as_str()).collect();
        return tool_result(
            format!("No bundled doc (Zepa v{ZEPA_DOCS_VERSION} snapshot) matches '{query}'. Topics: {}.", topics.join(", ")),
            json!({"ok": true, "matches": []}), false);
    }
    let matches: Vec<Value> = scored.into_iter().map(|(_, d)| d).collect();
    let text = matches
        .iter()
        .map(|d| {
            format!(
                "## {} (zepa://docs/{})\n{}",
                d["title"].as_str().unwrap_or(""),
                d["id"].as_str().unwrap_or(""),
                d["body"].as_str().unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    tool_result(
        text,
        json!({"ok": true, "zepa_version": ZEPA_DOCS_VERSION, "matches": matches}),
        false,
    )
}

fn example(name: Option<&str>) -> Value {
    let all = examples();
    let names: Vec<&str> = all.iter().filter_map(|e| e["name"].as_str()).collect();
    match name {
        None => tool_result(
            format!("Examples: {}", names.join(", ")),
            json!({"ok": true, "examples": names}),
            false,
        ),
        Some(n) => match all.iter().find(|e| e["name"].as_str() == Some(n)) {
            Some(e) => tool_result(
                e["source"].as_str().unwrap_or("").to_string(),
                json!({"ok": true, "example": e}),
                false,
            ),
            None => tool_error(format!("No example '{n}'. Available: {}", names.join(", "))),
        },
    }
}

// ------------------------------------------------------------ resources

fn resource_definitions() -> Value {
    let mut out = vec![
        json!({"uri": "zepa://packages/index", "name": "Zepa package registry index",
                              "description": "79 official packages (bundled snapshot unless ZEPA_REGISTRY_INDEX/URL set)",
                              "mimeType": "application/json"}),
    ];
    for d in docs() {
        out.push(
            json!({"uri": format!("zepa://docs/{}", d["id"].as_str().unwrap_or("")),
                        "name": d["title"], "mimeType": "text/plain"}),
        );
    }
    for e in examples() {
        out.push(
            json!({"uri": format!("zepa://examples/{}", e["name"].as_str().unwrap_or("")),
                        "name": format!("Example: {}", e["name"].as_str().unwrap_or("")),
                        "mimeType": "text/plain"}),
        );
    }
    Value::Array(out)
}

fn read_resource(params: &Value) -> Result<Value, (i64, String)> {
    let uri = params
        .get("uri")
        .and_then(Value::as_str)
        .ok_or((-32602, "resources/read requires params.uri".to_string()))?;
    let (mime, text) = if uri == "zepa://packages/index" {
        let (index, _source) = registry_index();
        ("application/json", index.to_string())
    } else if let Some(id) = uri.strip_prefix("zepa://docs/") {
        let d = docs()
            .into_iter()
            .find(|d| d["id"].as_str() == Some(id))
            .ok_or((-32602, format!("Unknown doc resource: {uri}")))?;
        (
            "text/plain",
            format!(
                "# {}\n\n{}",
                d["title"].as_str().unwrap_or(""),
                d["body"].as_str().unwrap_or("")
            ),
        )
    } else if let Some(name) = uri.strip_prefix("zepa://examples/") {
        let e = examples()
            .into_iter()
            .find(|e| e["name"].as_str() == Some(name))
            .ok_or((-32602, format!("Unknown example resource: {uri}")))?;
        ("text/plain", e["source"].as_str().unwrap_or("").to_string())
    } else {
        return Err((-32602, format!("Unknown resource: {uri}")));
    };
    Ok(json!({"contents": [{"uri": uri, "mimeType": mime, "text": text}]}))
}

// -------------------------------------------------------------- prompts

fn prompt_definitions() -> Value {
    json!([
        {"name": "new-zepa-app", "description": "Scaffold a new Zepa app the verified way",
         "arguments": [{"name": "name", "required": true}, {"name": "kind", "required": false, "description": "cli | web | library"}]},
        {"name": "fix-zepa-error", "description": "Fix a Zepa diagnostic using the check loop",
         "arguments": [{"name": "error", "required": true}]},
        {"name": "zepa-web-api", "description": "Build a Zepa Web API resource (honest v2.15 limits)",
         "arguments": [{"name": "resource", "required": true}]}
    ])
}

fn get_prompt(params: &Value) -> Result<Value, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((-32602, "prompts/get requires params.name".to_string()))?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let arg = |k: &str, d: &str| args.get(k).and_then(Value::as_str).unwrap_or(d).to_string();
    let text = match name {
        "new-zepa-app" => format!(
            "Create a new Zepa {} app named '{}'. Steps: 1) zepa_doctor to confirm the installed version. \
             2) zepa_docs_search 'cli' and zepa_example 'hello' for real syntax — never invent builtins. \
             3) Scaffold with `zepa new {}`. 4) Write code, then zepa_check + zepa_fmt_check until green. \
             Bundled docs are Zepa v{ZEPA_DOCS_VERSION}; http_serve is v2.15+, not v2.14.",
            arg("kind", "cli"), arg("name", "my_app"), arg("name", "my_app")),
        "fix-zepa-error" => format!(
            "Fix this Zepa error: {}\nLoop: run zepa_check on the file, read the diagnostic code/message/help, \
             search zepa_docs_search for the topic, apply the smallest fix, re-run zepa_check and zepa_fmt_check. \
             Repeat until check is green. Never claim fixed without a green check, and never invent syntax to silence an error.",
            arg("error", "(paste diagnostic)")),
        "zepa-web-api" => format!(
            "Build a Zepa Web API for resource '{}'. First zepa_docs_search 'web' for honest v{ZEPA_DOCS_VERSION} limits \
             (dispatch core, http_serve available in v2.15 as a loopback dev server with no TLS, SQLite runs, argon2id pending) \
             and zepa_search_packages 'web'. Write routes/handlers using only documented syntax, then zepa_check until green. \
             State clearly that serving needs v2.15+ and is not production hosting.",
            arg("resource", "items")),
        other => return Err((-32602, format!("Unknown prompt: {other}"))),
    };
    Ok(json!({"description": name,
              "messages": [{"role": "user", "content": {"type": "text", "text": text}}]}))
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    fn call(req: Value) -> Value {
        handle_request(&req).expect("response")
    }

    #[test]
    fn discover_and_initialize() {
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"server/discover","params":{}}));
        assert_eq!(r["result"]["serverInfo"]["name"], "zepa-mcp");
        assert!(r["result"]["supportedVersions"]
            .as_array()
            .unwrap()
            .contains(&json!("2026-07-28")));
        let r = call(json!({"jsonrpc":"2.0","id":2,"method":"initialize",
                            "params":{"protocolVersion":"2025-06-18"}}));
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        // Notification: no response.
        assert!(
            handle_request(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
                .is_none()
        );
    }

    #[test]
    fn tools_list_has_nine_tools_incl_sandboxed_run() {
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}));
        let tools = r["result"]["tools"].as_array().unwrap();
        let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(names.len(), 9);
        assert!(names.contains(&"zepa_run"));
        // Inline source only: the run schema must not accept a path.
        let run = tools.iter().find(|t| t["name"] == "zepa_run").unwrap();
        assert_eq!(run["inputSchema"]["required"], json!(["source"]));
        assert!(run["inputSchema"]["properties"].get("path").is_none());
        assert_eq!(
            run["inputSchema"]["properties"]["timeout_ms"]["maximum"],
            10000
        );
    }

    #[test]
    fn tool_annotations_present_and_honest() {
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}));
        let tools = r["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 9);
        for t in tools {
            let a = &t["annotations"];
            for hint in [
                "readOnlyHint",
                "destructiveHint",
                "idempotentHint",
                "openWorldHint",
            ] {
                assert!(
                    a[hint].is_boolean(),
                    "tool {} missing boolean {hint}: {a}",
                    t["name"]
                );
            }
            // Nothing here may claim to be destructive.
            assert_eq!(a["destructiveHint"], false, "tool {}", t["name"]);
            assert_eq!(a["idempotentHint"], true, "tool {}", t["name"]);
        }
        let ann =
            |name: &str| tools.iter().find(|t| t["name"] == name).unwrap()["annotations"].clone();
        // Eight read-only tools; only the registry pair is open-world
        // (ZEPA_REGISTRY_URL fetch), the rest are local/bundled.
        for name in [
            "zepa_doctor",
            "zepa_check",
            "zepa_fmt_check",
            "zepa_lint",
            "zepa_docs_search",
            "zepa_example",
        ] {
            assert_eq!(
                ann(name),
                json!({"readOnlyHint": true, "destructiveHint": false,
                       "idempotentHint": true, "openWorldHint": false}),
                "tool {name}"
            );
        }
        for name in ["zepa_search_packages", "zepa_package_info"] {
            assert_eq!(
                ann(name),
                json!({"readOnlyHint": true, "destructiveHint": false,
                       "idempotentHint": true, "openWorldHint": true}),
                "tool {name}"
            );
        }
        // zepa_run executes code: not read-only. Filesystem/network
        // denied + temp dir removed + no persisted state: not
        // destructive, idempotent in effect, closed world.
        assert_eq!(
            ann("zepa_run"),
            json!({"readOnlyHint": false, "destructiveHint": false,
                   "idempotentHint": true, "openWorldHint": false})
        );
    }

    /// Tests that touch ZEPA_BIN must not race each other.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Real zepa binary for run tests: ZEPA_BIN if it points at a real
    /// file, else `zepa` on PATH, else None (CI has no zepa binary;
    /// those tests then skip loudly instead of faking a pass).
    fn zepa_bin_for_tests() -> Option<String> {
        if let Ok(bin) = std::env::var("ZEPA_BIN") {
            return Path::new(&bin).is_file().then_some(bin);
        }
        let path = std::env::var_os("PATH")?;
        for dir in std::env::split_paths(&path) {
            for name in ["zepa", "zepa.exe"] {
                let cand = dir.join(name);
                if cand.is_file() {
                    return Some(cand.to_string_lossy().into_owned());
                }
            }
        }
        None
    }

    fn run_tool(source: &str, timeout_ms: Option<u64>) -> Option<Value> {
        let bin = zepa_bin_for_tests()?;
        std::env::set_var("ZEPA_BIN", &bin);
        let mut arguments = json!({"source": source});
        if let Some(ms) = timeout_ms {
            arguments["timeout_ms"] = json!(ms);
        }
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"zepa_run","arguments":arguments}}));
        Some(r["result"].clone())
    }

    #[test]
    fn run_hello_ok() {
        let _guard = ENV_LOCK.lock().unwrap();
        let Some(r) = run_tool("say \"Hello, Zepa\"\n", None) else {
            eprintln!("SKIP run_hello_ok: no zepa binary (set ZEPA_BIN)");
            return;
        };
        assert_eq!(r["isError"], false);
        let s = &r["structuredContent"];
        assert_eq!(s["ok"], true);
        assert_eq!(s["exit_code"], 0);
        assert!(s["stdout"].as_str().unwrap().contains("Hello, Zepa"));
        assert_eq!(s["timed_out"], false);
        assert_eq!(s["truncated"], false);
    }

    #[test]
    fn run_filesystem_write_denied_untrusted() {
        let _guard = ENV_LOCK.lock().unwrap();
        // Absolute target inside a test-owned dir: if untrusted mode
        // failed to deny the write, the file would survive the run
        // (it is outside the runner's temp cwd) and fail this test.
        let dir = fresh_temp_dir().unwrap();
        let target = dir.0.join("pwned.txt");
        let target_src = target.to_string_lossy().replace('\\', "/");
        let source = format!("write_lines(\"{target_src}\", [\"x\"])\nsay \"wrote\"\n");
        let Some(r) = run_tool(&source, None) else {
            eprintln!("SKIP run_filesystem_write_denied_untrusted: no zepa binary (set ZEPA_BIN)");
            return;
        };
        let s = &r["structuredContent"];
        assert_eq!(s["ok"], false);
        assert_ne!(s["exit_code"], 0);
        assert!(
            s["stderr"]
                .as_str()
                .unwrap()
                .contains("filesystem access is disabled in untrusted mode"),
            "stderr was: {}",
            s["stderr"]
        );
        assert!(!target.exists(), "untrusted run created {target:?}");
    }

    #[test]
    fn run_timeout_kills_long_sleep() {
        let _guard = ENV_LOCK.lock().unwrap();
        let started = Instant::now();
        let Some(r) = run_tool("sleep(60000)\nsay \"done\"\n", Some(300)) else {
            eprintln!("SKIP run_timeout_kills_long_sleep: no zepa binary (set ZEPA_BIN)");
            return;
        };
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "timeout kill took {:?}",
            started.elapsed()
        );
        assert_eq!(r["isError"], true);
        let s = &r["structuredContent"];
        assert_eq!(s["ok"], false);
        assert_eq!(s["timed_out"], true);
        assert!(s["exit_code"].is_null());
        assert!(!s["stdout"].as_str().unwrap().contains("done"));
    }

    #[test]
    fn run_rejects_path_and_missing_source() {
        let r = zepa_run(&json!({"path": "main.zp"}));
        assert_eq!(r["isError"], true);
        assert!(r["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("no path argument"));
        let r = zepa_run(&json!({}));
        assert_eq!(r["isError"], true);
    }

    #[test]
    fn path_escape_rejected_absolute_allowed() {
        assert!(resolve_path("../outside.zp").is_err());
        assert!(resolve_path("a/../../outside.zp").is_err());
        assert!(resolve_path("main.zp").is_ok());
        // Platform-true absolute path ("/tmp/..." is not absolute on Windows).
        let abs = std::env::temp_dir().join("main.zp");
        assert!(resolve_path(abs.to_str().unwrap()).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_escape_rejected_inside_link_allowed() {
        use std::os::unix::fs::symlink;
        let base = fresh_temp_dir().unwrap();
        let outside = fresh_temp_dir().unwrap();
        let base_canon = base.0.canonicalize().unwrap();
        std::fs::create_dir(base.0.join("sub")).unwrap();
        std::fs::write(base.0.join("sub").join("ok.zp"), "say \"ok\"\n").unwrap();
        std::fs::write(outside.0.join("secret.zp"), "say \"secret\"\n").unwrap();
        // Directory link, file link, and dangling link, all escaping.
        symlink(&outside.0, base.0.join("dir_link")).unwrap();
        symlink(outside.0.join("secret.zp"), base.0.join("file_link.zp")).unwrap();
        symlink(
            outside.0.join("missing.zp"),
            base.0.join("dangling_link.zp"),
        )
        .unwrap();
        // Relative dangling link escaping via `..`.
        symlink("../outside-missing.zp", base.0.join("rel_dangling.zp")).unwrap();
        // Link that stays inside, plus a chain through it.
        symlink(base.0.join("sub"), base.0.join("inside_link")).unwrap();

        for escape in [
            "dir_link/secret.zp",
            "dir_link",
            "file_link.zp",
            "dangling_link.zp",
            "rel_dangling.zp",
            // `..` applies to the canonical target: dir_link/.. is
            // the parent of the outside dir, not the base.
            "dir_link/../secret.zp",
            "inside_link/../../outside.zp",
        ] {
            assert!(
                resolve_path_in(escape, &base.0).is_err(),
                "symlink escape not rejected: {escape}"
            );
        }
        // Stepping out and back in by name is still an escape.
        let reenter = format!(
            "../{}/sub/ok.zp",
            base_canon.file_name().unwrap().to_string_lossy()
        );
        assert!(resolve_path_in(&reenter, &base.0).is_err(), "{reenter}");

        // Inside link resolves to the real target; plain and
        // not-yet-existing paths inside are fine.
        assert_eq!(
            resolve_path_in("inside_link/ok.zp", &base.0).unwrap(),
            base_canon.join("sub").join("ok.zp")
        );
        assert_eq!(
            resolve_path_in("sub/../sub/ok.zp", &base.0).unwrap(),
            base_canon.join("sub").join("ok.zp")
        );
        assert_eq!(
            resolve_path_in("new_dir/main.zp", &base.0).unwrap(),
            base_canon.join("new_dir").join("main.zp")
        );
        assert_eq!(resolve_path_in(".", &base.0).unwrap(), base_canon);
    }

    #[cfg(unix)]
    fn write_script(dir: &Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("child.sh");
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// True once `pid` is gone or a zombie awaiting reaping by init
    /// (a killed grandchild reparents; its zombie is dead either way).
    #[cfg(unix)]
    fn pid_gone(pid: u32) -> bool {
        #[cfg(target_os = "linux")]
        {
            match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
                Err(_) => true,
                Ok(stat) => stat
                    .rsplit(") ")
                    .next()
                    .map(|rest| rest.starts_with('Z'))
                    .unwrap_or(false),
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            !Command::new("kill")
                .args(["-0", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
    }

    #[cfg(unix)]
    fn assert_pid_gone(pid: u32) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if pid_gone(pid) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("grandchild pid {pid} still alive after process-group kill");
    }

    #[cfg(unix)]
    fn read_pidfile(path: &Path) -> u32 {
        std::fs::read_to_string(path)
            .unwrap()
            .trim()
            .parse()
            .unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn timeout_kills_whole_process_group() {
        // Leader waits on a background grandchild that inherits the
        // output pipes: killing only the leader would leave the
        // grandchild alive and block the reader joins for 30s.
        let dir = fresh_temp_dir().unwrap();
        let script = write_script(&dir.0, "#!/bin/sh\nsleep 30 &\necho $! > \"$1\"\nwait\n");
        let pidfile = dir.0.join("grandchild.pid");
        let started = Instant::now();
        let out = run_cmd_opts(
            script.to_str().unwrap(),
            &[pidfile.to_str().unwrap()],
            Duration::from_millis(300),
            None,
            None,
            true,
        )
        .unwrap();
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "group kill took {:?}",
            started.elapsed()
        );
        assert!(out.timed_out);
        assert_eq!(out.status, None);
        assert_pid_gone(read_pidfile(&pidfile));
    }

    #[cfg(unix)]
    #[test]
    fn leader_exit_kills_leftover_group_members() {
        // Leader exits immediately, leaving a grandchild holding the
        // stdout pipe: the call must still return promptly and leave
        // nothing running.
        let dir = fresh_temp_dir().unwrap();
        let script = write_script(
            &dir.0,
            "#!/bin/sh\nsleep 30 &\necho $! > \"$1\"\necho done\n",
        );
        let pidfile = dir.0.join("grandchild.pid");
        let started = Instant::now();
        let out = run_cmd_opts(
            script.to_str().unwrap(),
            &[pidfile.to_str().unwrap()],
            Duration::from_secs(10),
            None,
            None,
            true,
        )
        .unwrap();
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "leftover-group cleanup took {:?}",
            started.elapsed()
        );
        assert!(!out.timed_out);
        assert_eq!(out.status, Some(0));
        assert!(out.stdout.contains("done"), "stdout: {}", out.stdout);
        assert_pid_gone(read_pidfile(&pidfile));
    }

    #[test]
    fn packages_docs_examples() {
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"zepa_search_packages","arguments":{"query":"json"}}}));
        assert_eq!(r["result"]["isError"], false);
        assert!(
            r["result"]["structuredContent"]["total_matches"]
                .as_u64()
                .unwrap()
                >= 1
        );
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"zepa_package_info","arguments":{"name":"no-such-package-xyz"}}}));
        assert_eq!(r["result"]["isError"], true);
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"zepa_docs_search","arguments":{"query":"check json diagnostics"}}}));
        assert!(r["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("ZEPA-TYPE-001"));
        // The topic the query names ranks first, ahead of topics that
        // only mention the terms in passing.
        assert_eq!(
            r["result"]["structuredContent"]["matches"][0]["id"],
            "check-json"
        );
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"zepa_example","arguments":{"name":"hello"}}}));
        assert!(r["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Hello"));
    }

    #[test]
    fn docs_snapshot_topics_are_stable_and_sourced() {
        // mcp/data/docs.json is generated from skills/ by
        // tools/generate_docs_snapshot.py (CI --check fails on drift).
        // Topic ids are resource URIs (zepa://docs/<id>): renaming one
        // is a breaking change, so pin them here.
        let all = docs();
        let ids: Vec<&str> = all.iter().filter_map(|d| d["id"].as_str()).collect();
        assert_eq!(
            ids,
            [
                "cli",
                "check-json",
                "doctor-fmt-lint",
                "language-basics",
                "packages",
                "web-limits"
            ]
        );
        for d in &all {
            assert!(
                !d["title"].as_str().unwrap_or("").is_empty(),
                "doc {} has no title",
                d["id"]
            );
            assert!(
                !d["body"].as_str().unwrap_or("").trim().is_empty(),
                "doc {} has an empty body",
                d["id"]
            );
            // Provenance: every generated entry names its skill source.
            let sources = d["source"].as_array().expect("source list");
            assert!(!sources.is_empty(), "doc {} has no source", d["id"]);
            assert!(
                sources
                    .iter()
                    .all(|s| s.as_str().unwrap_or("").starts_with("skills/")),
                "doc {} source is not a skill section: {sources:?}",
                d["id"]
            );
        }
        // No-match search names the real topics, from the snapshot.
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"zepa_docs_search","arguments":{"query":"zzz-no-such-topic-zzz"}}}));
        let text = r["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("web-limits"), "topics missing: {text}");
    }

    #[test]
    fn resources_and_prompts_and_unknown() {
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"resources/read",
                            "params":{"uri":"zepa://docs/web-limits"}}));
        assert!(r["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("v2.15"));
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"prompts/get",
            "params":{"name":"fix-zepa-error","arguments":{"error":"ZEPA-TYPE-001"}}}));
        assert!(r["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap()
            .contains("zepa_check"));
        let r = call(json!({"jsonrpc":"2.0","id":1,"method":"bogus/method"}));
        assert_eq!(r["error"]["code"], -32601);
    }

    #[test]
    fn missing_cli_is_clear_error() {
        let _guard = ENV_LOCK.lock().unwrap();
        let previous = std::env::var("ZEPA_BIN").ok();
        std::env::set_var("ZEPA_BIN", "/nonexistent/zepa-xyz");
        let r = cli_tool(&["check", "--json"], Some("main.zp"), false);
        assert_eq!(r["isError"], true);
        assert!(r["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("ZEPA_BIN"));
        match previous {
            Some(v) => std::env::set_var("ZEPA_BIN", v),
            None => std::env::remove_var("ZEPA_BIN"),
        }
    }
}
