use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    sync::mpsc,
    thread,
    time::Duration,
};

fn start_test_bridge(extra_allow: &[String]) -> (std::net::SocketAddr, mpsc::Sender<()>) {
    let (shutdown_tx, shutdown_rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::channel();
    let extra = extra_allow.to_vec();

    thread::spawn(move || {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        ready_tx.send(addr).unwrap();

        let allowlist = crate::bridge::allowlist::Allowlist::new(&extra);

        loop {
            if shutdown_rx.try_recv().is_ok() {
                break;
            }
            match listener.accept() {
                Ok((stream, _)) => {
                    stream.set_nonblocking(false).ok();
                    handle_test_connection(stream, &allowlist);
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    let addr = ready_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    thread::sleep(Duration::from_millis(50));
    (addr, shutdown_tx)
}

fn handle_test_connection(
    mut stream: TcpStream,
    allowlist: &crate::bridge::allowlist::Allowlist,
) {
    use crate::bridge::protocol::{BridgeError, BridgeRequest, BridgeResult};
    use std::io::Read;

    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).ok();

    let request: BridgeRequest = match serde_json::from_str(line.trim()) {
        Ok(req) => req,
        Err(e) => {
            let err = BridgeError {
                error: format!("invalid request: {}", e),
            };
            let msg = serde_json::to_string(&err).unwrap_or_default();
            writeln!(stream, "\n{}", msg).ok();
            return;
        }
    };

    if !allowlist.is_allowed(&request.cmd) {
        let err = BridgeError {
            error: format!("command not allowed: {}", request.cmd),
        };
        let msg = serde_json::to_string(&err).unwrap_or_default();
        writeln!(stream, "\n{}", msg).ok();
        return;
    }

    let mut cmd = std::process::Command::new(&request.cmd);
    cmd.args(&request.args);
    if let Some(ref cwd) = request.cwd {
        cmd.current_dir(cwd);
    }
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(e) => {
            let err = BridgeError {
                error: format!("failed to spawn {}: {}", request.cmd, e),
            };
            let msg = serde_json::to_string(&err).unwrap_or_default();
            writeln!(stream, "\n{}", msg).ok();
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let mut stream_clone = stream.try_clone().unwrap();

    let stderr_thread = thread::spawn(move || {
        if let Some(mut stderr) = stderr {
            let mut buf = [0u8; 4096];
            loop {
                match stderr.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        stream_clone.write_all(&buf[..n]).ok();
                        stream_clone.flush().ok();
                    }
                    Err(_) => break,
                }
            }
        }
    });

    if let Some(mut stdout) = stdout {
        let mut buf = [0u8; 4096];
        loop {
            match stdout.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    stream.write_all(&buf[..n]).ok();
                    stream.flush().ok();
                }
                Err(_) => break,
            }
        }
    }

    stderr_thread.join().ok();

    let status = child.wait().unwrap();
    let exit_code = status.code().unwrap_or(1);
    let result = BridgeResult { exit_code };
    let msg = serde_json::to_string(&result).unwrap_or_default();
    write!(stream, "\n{}\n", msg).ok();
    stream.flush().ok();
}

fn send_request(addr: std::net::SocketAddr, request: &serde_json::Value) -> (String, Option<serde_json::Value>) {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();

    let payload = format!("{}\n", serde_json::to_string(request).unwrap());
    stream.write_all(payload.as_bytes()).unwrap();
    stream.flush().unwrap();

    let mut output = String::new();
    let mut buf = [0u8; 4096];

    loop {
        match std::io::Read::read(&mut stream, &mut buf) {
            Ok(0) => break,
            Ok(n) => {
                output.push_str(&String::from_utf8_lossy(&buf[..n]));
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => break,
            Err(_) => break,
        }
    }

    // Parse the last JSON line as the result
    let mut final_json: Option<serde_json::Value> = None;
    for line in output.lines().rev() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(trimmed) {
                final_json = Some(json);
                if let Some(pos) = output.rfind(trimmed) {
                    output = output[..pos].to_string();
                }
                break;
            }
        }
    }

    (output.trim_end().to_string(), final_json)
}

#[test]
fn bridge_allowed_command_succeeds() {
    let (addr, shutdown) = start_test_bridge(&[]);
    let request = serde_json::json!({"cmd": "echo", "args": ["hello"]});
    let (output, result) = send_request(addr, &request);

    assert!(output.contains("hello"), "expected 'hello' in output: {}", output);
    let result = result.expect("should have exit code JSON");
    assert_eq!(result["exit_code"], 0);

    shutdown.send(()).ok();
}

#[test]
fn bridge_disallowed_command_rejected() {
    let (addr, shutdown) = start_test_bridge(&[]);
    let request = serde_json::json!({"cmd": "rm", "args": ["-rf", "/"]});
    let (_, result) = send_request(addr, &request);

    let result = result.expect("should have error JSON");
    assert!(
        result["error"].as_str().unwrap().contains("not allowed"),
        "expected 'not allowed' error: {:?}",
        result
    );

    shutdown.send(()).ok();
}

#[test]
fn bridge_nonzero_exit_code_propagated() {
    let (addr, shutdown) = start_test_bridge(&["false".to_string()]);
    let request = serde_json::json!({"cmd": "false", "args": []});
    let (_, result) = send_request(addr, &request);

    let result = result.expect("should have exit code JSON");
    assert_ne!(result["exit_code"], 0, "false should exit non-zero");

    shutdown.send(()).ok();
}

#[test]
fn bridge_custom_allow_entries_work() {
    let (addr, shutdown) = start_test_bridge(&["cat".to_string()]);
    let request = serde_json::json!({"cmd": "cat", "args": ["/dev/null"]});
    let (_, result) = send_request(addr, &request);

    let result = result.expect("should have exit code JSON");
    assert_eq!(result["exit_code"], 0);

    shutdown.send(()).ok();
}

#[test]
fn bridge_working_directory_honored() {
    let (addr, shutdown) = start_test_bridge(&["ls".to_string()]);
    let request = serde_json::json!({"cmd": "ls", "args": [], "cwd": "/tmp"});
    let (_, result) = send_request(addr, &request);

    let result = result.expect("should have exit code JSON");
    assert_eq!(result["exit_code"], 0);

    shutdown.send(()).ok();
}
