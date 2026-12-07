use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[test]
fn agent_tui_runs_interactive_stdio_tui_by_default() {
    let output = run_until_marker(
        agent_command().args(["run", "examples/agent_tui.tether"]),
        "/tool cwd\n",
        "TLS cwd",
        None,
    );
    assert!(
        output.status.success(),
        "agent tui failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("tetherscript-agent-tui v0.5.2"));
    assert!(stdout.contains("TLS cwd"));
    assert!(stdout.contains("waiting for you"));
}

#[test]
fn agent_tui_exits_on_stdin_eof_instead_of_redrawing_forever() {
    let child = agent_command()
        .args(["run", "examples/agent_tui.tether"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("tetherscript binary should spawn");
    let output = wait_with_timeout(child, Duration::from_secs(10));
    assert!(
        output.status.success(),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("tui_read_event: end of input"));
    assert!(stdout.contains("waiting for you"));
}

#[test]
fn agent_tui_prompt_without_provider_stays_in_tui() {
    let mut child = agent_command()
        .args(["run", "examples/agent_tui.tether"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("tetherscript binary should spawn");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"hi\n/quit\n")
        .unwrap();
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("AGT provider"));
    assert!(stdout.contains("provider capability missing"));
    assert!(stdout.contains("waiting for you"));
}

#[test]
fn agent_tui_empty_multiline_send_returns_to_waiting() {
    let mut child = agent_command()
        .args(["run", "examples/agent_tui.tether"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("tetherscript binary should spawn");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"/multi\n/send\n/quit\n")
        .unwrap();
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("empty multiline ignored"));
    assert!(stdout.contains("waiting for you"));
}

#[test]
fn agent_tui_plain_answer_uses_one_provider_request() {
    let (addr, handle) = spawn_provider_with(vec![final_body()]);
    let output = run_until_marker(
        agent_command()
            .args([
                "run",
                "--grant-provider",
                &format!("http://{addr}"),
                "examples/agent_tui.tether",
            ])
            .env("TETHERSCRIPT_AGENT_MODEL", "test-model"),
        "hello\n",
        "done",
        Some(&handle),
    );
    let requests = handle.join().expect("provider thread should finish");
    assert!(
        output.status.success(),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(requests.len(), 1);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("AGT provider"));
    assert!(stdout.contains("done"));
}

#[test]
fn agent_tui_sends_tools_and_executes_model_tool_call() {
    let (addr, handle) = spawn_provider();
    let output = run_until_marker(
        agent_command()
            .args([
                "run",
                "--grant-provider",
                &format!("http://{addr}"),
                "examples/agent_tui.tether",
            ])
            .env("TETHERSCRIPT_AGENT_MODEL", "test-model"),
        "where am i?\n",
        "done",
        Some(&handle),
    );
    let requests = handle.join().expect("provider thread should finish");
    assert!(
        output.status.success(),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("tetherscript-agent-tui v0.5.2"));
    assert!(stdout.contains("waiting for you"));
    assert!(stdout.contains("TLS cwd"));
    assert!(stdout.contains("AGT provider"));
    assert!(stdout.contains("done"));
    assert!(requests[0].contains("\"tools\""));
    assert!(requests[0].contains("\"name\":\"cwd\""));
    assert!(requests[1].contains("\"tool_call_id\":\"call-1\""));
}

#[test]
fn agent_tui_restarts_after_http_tool_edits_script() {
    let root = temp_root("agent-tui-reload");
    std::fs::create_dir_all(&root).unwrap();
    let script = root.join("agent_tui_reload.tether");
    std::fs::copy("examples/agent_tui.tether", &script).unwrap();
    let script_text = script.to_string_lossy().into_owned();
    let (addr, handle) = spawn_provider_with(vec![
        append_call_body(&script_text),
        final_body().to_string(),
    ]);
    let output = run_until_marker(
        agent_command()
            .current_dir(&root)
            .arg("run")
            .arg("--grant-provider")
            .arg(format!("http://{addr}"))
            .arg(&script)
            .env("TETHERSCRIPT_AGENT_MODEL", "test-model"),
        "edit yourself\n",
        "source changed; restarting",
        Some(&handle),
    );
    let requests = handle.join().expect("provider thread should finish");
    assert!(
        output.status.success(),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("source changed; restarting"));
    assert!(stdout.contains("waiting for you"));
    assert_eq!(requests.len(), 2);
    assert!(!root.join(".tetherscript").join("reload").exists());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn agent_tui_rejects_invalid_self_edit_and_restores_source() {
    let root = temp_root("agent-tui-self-check");
    std::fs::create_dir_all(&root).unwrap();
    let script = root.join("agent_tui_guard.tether");
    std::fs::copy("examples/agent_tui.tether", &script).unwrap();
    let original = std::fs::read_to_string(&script).unwrap();
    let script_text = script.to_string_lossy().into_owned();
    let (addr, handle) = spawn_provider_with(vec![
        append_invalid_call_body(&script_text),
        final_body().to_string(),
    ]);
    let output = run_until_marker(
        agent_command()
            .current_dir(&root)
            .arg("run")
            .arg("--grant-provider")
            .arg(format!("http://{addr}"))
            .arg(&script)
            .env("TETHERSCRIPT_AGENT_MODEL", "test-model"),
        "break yourself\n",
        "candidate rejected",
        Some(&handle),
    );
    let requests = handle.join().expect("provider thread should finish");
    assert!(
        output.status.success(),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("candidate rejected"));
    assert!(!stdout.contains("source changed; restarting"));
    assert!(stdout.contains("waiting for you"));
    assert_eq!(requests.len(), 2);
    assert_eq!(std::fs::read_to_string(&script).unwrap(), original);
    assert!(!root.join(".tetherscript").join("reload").exists());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn legacy_run_mode_honors_hot_reload_marker() {
    let root = temp_root("legacy-hot-reload");
    std::fs::create_dir_all(&root).unwrap();
    let script = root.join("reload_once.tether");
    std::fs::write(
        &script,
        r#"// tetherscript: authority agent
// tetherscript: hot-reload

fn main() {
    let count_path = ".tetherscript/count.txt"
    fs_mkdir(".tetherscript")
    let previous = fs_read(count_path).unwrap_or("0")
    if previous == "0" {
        fs_write(count_path, "1")
        fs_write(".tetherscript/reload", process_args()[1])
        fs_write(process_args()[1], fs_read(process_args()[1]).unwrap() + "\n// changed\n")
        println("first")
        return nil
    }
    println("second")
}
"#,
    )
    .unwrap();
    let output = agent_command()
        .current_dir(&root)
        .arg(&script)
        .output()
        .expect("tetherscript binary should run");
    assert!(
        output.status.success(),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "first\nsecond\n");
    assert!(!root.join(".tetherscript").join("reload").exists());
    let _ = std::fs::remove_dir_all(root);
}

fn agent_command() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tetherscript"));
    cmd.env("TETHERSCRIPT_AGENT_SESSION_PATH", isolated_session_path())
        .env("CODETETHER_DISABLE_ENV_FALLBACK", "1")
        .env_remove("TETHERSCRIPT_PROVIDER")
        .env_remove("TETHERSCRIPT_AGENT_PROVIDER")
        .env_remove("TETHERSCRIPT_PROVIDER_ENDPOINT")
        .env_remove("VAULT_ADDR")
        .env_remove("VAULT_TOKEN");
    cmd
}

fn isolated_session_path() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "tetherscript-agent-test-{}-{nonce}.jsonl",
        std::process::id()
    ))
}

fn wait_with_timeout(mut child: Child, timeout: Duration) -> Output {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output().unwrap();
        }
        thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    let output = child.wait_with_output().unwrap();
    panic!(
        "agent tui did not exit before timeout; stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Send `prompt`, wait until the TUI prints `marker` and the mock provider has
/// served every scripted response, and only then quit. Writing `/quit` together
/// with the prompt raced the agent turn: under load the TUI consumed `/quit`
/// before the model's tool call ran, which flaked on scheduler timing.
fn run_until_marker(
    command: &mut Command,
    prompt: &str,
    marker: &str,
    provider: Option<&thread::JoinHandle<Vec<String>>>,
) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("tetherscript binary should spawn");
    let mut stdout = child.stdout.take().expect("stdout is piped");
    let marker = marker.to_owned();
    let seen = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&seen);
    let reader = thread::spawn(move || {
        let mut text = String::new();
        let mut buf = [0u8; 2048];
        loop {
            match stdout.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    text.push_str(&String::from_utf8_lossy(&buf[..n]));
                    if text.contains(marker.as_str()) {
                        flag.store(true, Ordering::SeqCst);
                    }
                }
            }
        }
        text
    });
    let _ = child.stdin.as_mut().unwrap().write_all(prompt.as_bytes());
    let deadline = Instant::now() + Duration::from_secs(30);
    let served = || provider.map_or(true, |handle| handle.is_finished());
    while !(seen.load(Ordering::SeqCst) && served())
        && !reader.is_finished()
        && Instant::now() < deadline
    {
        thread::sleep(Duration::from_millis(25));
    }
    let _ = child.stdin.as_mut().unwrap().write_all(b"/quit\n");
    drop(child.stdin.take());
    let output = wait_with_timeout(child, Duration::from_secs(20));
    let text = reader.join().expect("stdout reader should finish");
    Output {
        status: output.status,
        stdout: text.into_bytes(),
        stderr: output.stderr,
    }
}

fn spawn_provider() -> (String, thread::JoinHandle<Vec<String>>) {
    spawn_provider_with(vec![tool_call_body(), final_body()])
}

fn spawn_provider_with<T: Into<String>>(
    bodies: Vec<T>,
) -> (String, thread::JoinHandle<Vec<String>>) {
    let bodies: Vec<String> = bodies.into_iter().map(Into::into).collect();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let handle = thread::spawn(move || {
        let mut requests = Vec::new();
        listener.set_nonblocking(true).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while requests.len() < bodies.len() && Instant::now() < deadline {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    stream.set_nonblocking(false).unwrap();
                    requests.push(read_request(&mut stream));
                    write_response(&mut stream, &bodies[requests.len() - 1]);
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(err) => panic!("provider accept failed: {err}"),
            }
        }
        requests
    });
    (addr, handle)
}

fn read_request(stream: &mut TcpStream) -> String {
    let mut bytes = Vec::new();
    let mut buf = [0u8; 512];
    while !bytes.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = stream.read(&mut buf).unwrap();
        bytes.extend_from_slice(&buf[..n]);
    }
    let header_len = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
    let len = content_len(&String::from_utf8_lossy(&bytes[..header_len]));
    while bytes.len() < header_len + len {
        let n = stream.read(&mut buf).unwrap();
        bytes.extend_from_slice(&buf[..n]);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn content_len(head: &str) -> usize {
    head.lines()
        .find_map(|line| line.strip_prefix("Content-Length: "))
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0)
}

fn write_response(stream: &mut TcpStream, body: &str) {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    )
    .unwrap();
}

fn tool_call_body() -> &'static str {
    r#"{"choices":[{"message":{"role":"assistant","content":"","tool_calls":[{"id":"call-1","type":"function","function":{"name":"cwd","arguments":"{}"}}]}}]}"#
}

fn final_body() -> &'static str {
    r#"{"choices":[{"message":{"role":"assistant","content":"done"}}]}"#
}

fn append_call_body(path: &str) -> String {
    let args = format!(
        "{{\"path\":{},\"body\":\"\\n// hot reload smoke\\n\"}}",
        json_string(path)
    );
    format!(
        "{{\"choices\":[{{\"message\":{{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{{\"id\":\"call-append\",\"type\":\"function\",\"function\":{{\"name\":\"append\",\"arguments\":{}}}}}]}}}}]}}",
        json_string(&args)
    )
}

fn append_invalid_call_body(path: &str) -> String {
    let args = format!(
        "{{\"path\":{},\"body\":\"\\nfn broken( {{\\n\"}}",
        json_string(path)
    );
    format!(
        "{{\"choices\":[{{\"message\":{{\"role\":\"assistant\",\"content\":\"\",\"tool_calls\":[{{\"id\":\"call-invalid\",\"type\":\"function\",\"function\":{{\"name\":\"append\",\"arguments\":{}}}}}]}}}}]}}",
        json_string(&args)
    )
}

fn json_string(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "\\r")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

fn temp_root(name: &str) -> PathBuf {
    let tick = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("{name}-{}-{tick}", std::process::id()))
}
