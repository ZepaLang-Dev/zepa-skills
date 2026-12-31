//! Integration tests for the zepa-mcp stdio protocol: spawn the real
//! binary, feed newline-delimited JSON-RPC, and assert on the wire
//! responses. Covers malformed input, notifications, unknown tools,
//! and oversize requests — each followed by a valid request where
//! relevant, proving the server survives and stays in sync.
//!
//! Assertions are on raw response lines (compact JSON), so the tests
//! need no dev-dependencies beyond std.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PING_2: &str = "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\n";

/// Run the server over `input`, close stdin, and return stdout.
/// Panics (after killing the child) if the server does not exit
/// within 10s of EOF, so a hang fails the test instead of the suite.
fn run_server(input: &[u8]) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_zepa-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn zepa-mcp");
    let mut stdin = child.stdin.take().expect("child stdin");
    let input = input.to_vec();
    // Writer on its own thread: oversize inputs exceed the pipe
    // buffer, and the server must drain them while we write.
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
        // Dropping stdin here sends EOF.
    });
    let mut stdout = child.stdout.take().expect("child stdout");
    let reader = std::thread::spawn(move || {
        let mut out = String::new();
        let _ = stdout.read_to_string(&mut out);
        out
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("zepa-mcp did not exit within 10s of stdin EOF");
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => panic!("waiting for zepa-mcp failed: {e}"),
        }
    }
    writer.join().expect("writer thread");
    reader.join().expect("reader thread")
}

fn lines(out: &str) -> Vec<&str> {
    out.lines().filter(|l| !l.trim().is_empty()).collect()
}

#[test]
fn malformed_json_is_parse_error_and_server_survives() {
    let out = run_server(format!("not json {{\n{PING_2}").as_bytes());
    let lines = lines(&out);
    assert_eq!(lines.len(), 2, "stdout: {out}");
    assert!(lines[0].contains("\"id\":null"), "{}", lines[0]);
    assert!(lines[0].contains("\"code\":-32700"), "{}", lines[0]);
    assert!(lines[0].contains("Parse error"), "{}", lines[0]);
    // Still in sync: the next request is answered normally.
    assert!(lines[1].contains("\"id\":2"), "{}", lines[1]);
    assert!(lines[1].contains("\"result\":{}"), "{}", lines[1]);
}

#[test]
fn invalid_utf8_is_parse_error_and_server_survives() {
    let mut input = vec![0xff, 0xfe, b'\n'];
    input.extend_from_slice(PING_2.as_bytes());
    let out = run_server(&input);
    let lines = lines(&out);
    assert_eq!(lines.len(), 2, "stdout: {out}");
    assert!(lines[0].contains("\"code\":-32700"), "{}", lines[0]);
    assert!(lines[0].contains("invalid UTF-8"), "{}", lines[0]);
    assert!(lines[1].contains("\"id\":2"), "{}", lines[1]);
}

#[test]
fn non_object_and_missing_method_are_invalid_request() {
    // Batch arrays / scalars are not JSON-RPC objects; an id with no
    // method (and no result/error) is an invalid request. All get
    // -32600 instead of being silently dropped.
    let input = format!("[]\n42\n\"hello\"\n{{\"jsonrpc\":\"2.0\",\"id\":9}}\n{PING_2}");
    let out = run_server(input.as_bytes());
    let lines = lines(&out);
    assert_eq!(lines.len(), 5, "stdout: {out}");
    for line in &lines[..3] {
        assert!(line.contains("\"id\":null"), "{line}");
        assert!(line.contains("\"code\":-32600"), "{line}");
    }
    assert!(lines[3].contains("\"id\":9"), "{}", lines[3]);
    assert!(lines[3].contains("\"code\":-32600"), "{}", lines[3]);
    assert!(lines[3].contains("missing method"), "{}", lines[3]);
    assert!(lines[4].contains("\"id\":2"), "{}", lines[4]);
    assert!(lines[4].contains("\"result\":{}"), "{}", lines[4]);
}

#[test]
fn notifications_and_client_responses_get_no_response() {
    // Known and unknown notifications, plus a client response
    // (id + result, no method): none may be answered. Only the
    // ping response comes back.
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/cancelled\",\"params\":{\"requestId\":1}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"bogus/notification\",\"params\":{}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":99,\"result\":{}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"ping\"}\n",
    );
    let out = run_server(input.as_bytes());
    let lines = lines(&out);
    assert_eq!(lines.len(), 1, "stdout: {out}");
    assert!(lines[0].contains("\"id\":7"), "{}", lines[0]);
    assert!(lines[0].contains("\"result\":{}"), "{}", lines[0]);
}

#[test]
fn unknown_tool_is_error_and_server_survives() {
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",",
        "\"params\":{\"name\":\"no_such_tool_xyz\",\"arguments\":{}}}\n",
    )
    .to_string()
        + PING_2;
    let out = run_server(input.as_bytes());
    let lines = lines(&out);
    assert_eq!(lines.len(), 2, "stdout: {out}");
    assert!(lines[0].contains("\"id\":3"), "{}", lines[0]);
    assert!(lines[0].contains("\"code\":-32602"), "{}", lines[0]);
    assert!(
        lines[0].contains("Unknown tool: no_such_tool_xyz"),
        "{}",
        lines[0]
    );
    assert!(!lines[0].contains("\"result\""), "{}", lines[0]);
    assert!(lines[1].contains("\"id\":2"), "{}", lines[1]);
    assert!(lines[1].contains("\"result\":{}"), "{}", lines[1]);
}

#[test]
fn unknown_method_is_method_not_found() {
    let out = run_server(b"{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"bogus/method\"}\n");
    let lines = lines(&out);
    assert_eq!(lines.len(), 1, "stdout: {out}");
    assert!(lines[0].contains("\"id\":4"), "{}", lines[0]);
    assert!(lines[0].contains("\"code\":-32601"), "{}", lines[0]);
    assert!(lines[0].contains("Method not found"), "{}", lines[0]);
}

#[test]
fn oversize_run_source_is_rejected() {
    // One byte over the 256 KiB zepa_run source cap: rejected as a
    // tool error before any CLI is spawned, naming both sizes.
    let source = "a".repeat(256 * 1024 + 1);
    let input = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":\
         {{\"name\":\"zepa_run\",\"arguments\":{{\"source\":\"{source}\"}}}}}}\n"
    );
    let out = run_server(input.as_bytes());
    let lines = lines(&out);
    assert_eq!(lines.len(), 1, "stdout: {out}");
    assert!(lines[0].contains("\"id\":5"), "{}", lines[0]);
    assert!(lines[0].contains("\"isError\":true"), "{}", lines[0]);
    assert!(lines[0].contains("262145 bytes"), "{}", lines[0]);
    assert!(lines[0].contains("limit is 262144 bytes"), "{}", lines[0]);
}

#[test]
fn run_source_at_exact_limit_is_not_rejected_for_size() {
    // Exactly at the cap passes the size check; what happens next
    // (missing CLI here, program error where zepa is installed) is
    // environment-dependent, but it must not be the size rejection.
    let source = "a".repeat(256 * 1024);
    let input = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":5,\"method\":\"tools/call\",\"params\":\
         {{\"name\":\"zepa_run\",\"arguments\":{{\"source\":\"{source}\"}}}}}}\n"
    );
    let out = run_server(input.as_bytes());
    let lines = lines(&out);
    assert_eq!(lines.len(), 1, "stdout: {out}");
    assert!(lines[0].contains("\"id\":5"), "{}", lines[0]);
    assert!(
        !lines[0].contains("limit is 262144"),
        "exact-limit source rejected for size: {}",
        lines[0]
    );
}

#[test]
fn oversize_request_line_is_rejected_and_server_survives() {
    // A single line over the 4 MiB request cap is drained and
    // rejected with -32600, never buffered whole, and the next
    // request is still answered (stream stayed in sync).
    let mut input = vec![b'a'; 4 * 1024 * 1024 + 1024];
    input.push(b'\n');
    input.extend_from_slice(PING_2.as_bytes());
    let out = run_server(&input);
    let lines = lines(&out);
    assert_eq!(lines.len(), 2, "stdout: {out}");
    assert!(lines[0].contains("\"id\":null"), "{}", lines[0]);
    assert!(lines[0].contains("\"code\":-32600"), "{}", lines[0]);
    assert!(lines[0].contains("4194304"), "{}", lines[0]);
    assert!(lines[1].contains("\"id\":2"), "{}", lines[1]);
    assert!(lines[1].contains("\"result\":{}"), "{}", lines[1]);
}
