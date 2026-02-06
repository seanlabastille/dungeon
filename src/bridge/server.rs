use std::{
    io::{BufRead, BufReader, Read as _, Write},
    net::{TcpListener, TcpStream},
    process::{Command, Stdio},
    sync::mpsc,
};

use crate::error::AppError;

use super::{
    allowlist::Allowlist,
    protocol::{BridgeError, BridgeRequest, BridgeResult},
};

pub fn run_bridge(addr: &str, extra_allow: &[String]) -> Result<(), AppError> {
    let allowlist = Allowlist::new(extra_allow);
    let listener = TcpListener::bind(addr)
        .map_err(|e| AppError::message(format!("failed to bind {}: {}", addr, e)))?;

    eprintln!("dungeon bridge listening on {}", listener.local_addr().unwrap());

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(e) = handle_connection(stream, &allowlist) {
                    eprintln!("bridge: connection error: {}", e);
                }
            }
            Err(e) => {
                eprintln!("bridge: accept error: {}", e);
            }
        }
    }

    Ok(())
}

/// Run the bridge with a shutdown channel. Returns the bound address.
/// Useful for tests that need to stop the server gracefully.
pub fn run_bridge_with_shutdown(
    addr: &str,
    extra_allow: &[String],
    shutdown: mpsc::Receiver<()>,
) -> Result<std::net::SocketAddr, AppError> {
    let allowlist = Allowlist::new(extra_allow);
    let listener = TcpListener::bind(addr)
        .map_err(|e| AppError::message(format!("failed to bind {}: {}", addr, e)))?;

    let bound_addr = listener
        .local_addr()
        .map_err(|e| AppError::message(format!("failed to get local addr: {}", e)))?;

    listener
        .set_nonblocking(true)
        .map_err(|e| AppError::message(format!("failed to set nonblocking: {}", e)))?;

    loop {
        if shutdown.try_recv().is_ok() {
            break;
        }

        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).ok();
                if let Err(e) = handle_connection(stream, &allowlist) {
                    eprintln!("bridge: connection error: {}", e);
                }
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(e) => {
                eprintln!("bridge: accept error: {}", e);
            }
        }
    }

    Ok(bound_addr)
}

fn handle_connection(mut stream: TcpStream, allowlist: &Allowlist) -> Result<(), AppError> {
    let mut reader = BufReader::new(stream.try_clone().map_err(AppError::Io)?);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(AppError::Io)?;

    let request: BridgeRequest = match serde_json::from_str(line.trim()) {
        Ok(req) => req,
        Err(e) => {
            let err = BridgeError {
                error: format!("invalid request: {}", e),
            };
            let msg = serde_json::to_string(&err).unwrap_or_default();
            writeln!(stream, "\n{}", msg).ok();
            return Ok(());
        }
    };

    if !allowlist.is_allowed(&request.cmd) {
        let err = BridgeError {
            error: format!("command not allowed: {}", request.cmd),
        };
        let msg = serde_json::to_string(&err).unwrap_or_default();
        writeln!(stream, "\n{}", msg).ok();
        return Ok(());
    }

    let mut cmd = Command::new(&request.cmd);
    cmd.args(&request.args);
    if let Some(ref cwd) = request.cwd {
        cmd.current_dir(cwd);
    }
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(e) => {
            let err = BridgeError {
                error: format!("failed to spawn {}: {}", request.cmd, e),
            };
            let msg = serde_json::to_string(&err).unwrap_or_default();
            writeln!(stream, "\n{}", msg).ok();
            return Ok(());
        }
    };

    // Stream merged stdout+stderr to the TCP connection
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let mut stream_clone = stream.try_clone().map_err(AppError::Io)?;

    let stderr_thread = std::thread::spawn(move || {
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

    let status = child.wait().map_err(AppError::Io)?;
    let exit_code = status.code().unwrap_or(1);
    let result = BridgeResult { exit_code };
    let msg = serde_json::to_string(&result).unwrap_or_default();
    write!(stream, "\n{}\n", msg).ok();
    stream.flush().ok();

    Ok(())
}
