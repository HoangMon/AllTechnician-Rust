//! Chạy tiến trình hệ thống (DISM, BCDEdit, DiskPart, Robocopy, PowerShell Base64)
//! hoàn toàn bất đồng bộ, không hiện cửa sổ CMD đen (`CREATE_NO_WINDOW`) và lọc sạch lỗi CLIXML.

use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use regex::Regex;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct ProcessResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl ProcessResult {
    pub fn success(&self) -> bool {
        self.exit_code == 0
    }
}

/// Giải quyết đường dẫn file thực thi hệ thống trong System32 (hoặc Sysnative nếu chạy WoW64).
pub fn resolve_system_executable(file_name: &str) -> String {
    let trimmed = file_name.trim().trim_matches('"');
    if trimmed.contains('\\') || trimmed.contains('/') {
        return trimmed.to_string();
    }
    let win_dir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    let sys32 = PathBuf::from(&win_dir).join("System32");
    let candidate = sys32.join(trimmed);
    if candidate.exists() {
        return candidate.to_string_lossy().to_string();
    }
    if !trimmed.to_ascii_lowercase().ends_with(".exe") {
        let with_exe = sys32.join(format!("{}.exe", trimmed));
        if with_exe.exists() {
            return with_exe.to_string_lossy().to_string();
        }
    }
    trimmed.to_string()
}

/// Base64 encoder nhẹ (không cần thêm crate ngoài).
pub fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((bytes.len() + 2) / 3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Mã hóa script PowerShell sang UTF-16LE + Base64 chuẩn `-EncodedCommand`.
pub fn encode_powershell_utf16le_base64(script: &str) -> String {
    let mut bytes = Vec::with_capacity(script.len() * 2);
    for u in script.encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    base64_encode(&bytes)
}

/// Lọc thông báo lỗi sạch từ chuỗi `#< CLIXML` của PowerShell.
pub fn clean_powershell_clixml_error(raw: &str) -> String {
    if !raw.contains("#< CLIXML") && !raw.contains("<Objs ") {
        return raw.trim().to_string();
    }
    let re = Regex::new(r#"(?s)<S S="Error">(.*?)</S>"#).unwrap();
    let mut combined = String::new();
    for cap in re.captures_iter(raw) {
        if let Some(m) = cap.get(1) {
            combined.push_str(m.as_str());
        }
    }
    if combined.is_empty() {
        return raw.trim().to_string();
    }
    combined
        .replace("_x000D__x000A_", "\n")
        .replace("_x000A_", "\n")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .trim()
        .to_string()
}

fn is_clixml_noise(line: &str) -> bool {
    let t = line.trim();
    t.is_empty()
        || t.contains("#< CLIXML")
        || t.contains("<Objs Version=")
        || t.contains("Preparing modules for first use")
}

/// Chạy tiến trình với tham số dòng lệnh và stream stdout/stderr theo thời gian thực.
pub async fn run_process<F>(
    exe: &str,
    args: &[&str],
    mut on_line: F,
    timeout: Duration,
) -> ProcessResult
where
    F: FnMut(String) + Send,
{
    let resolved = resolve_system_executable(exe);
    let mut cmd = Command::new(&resolved);
    cmd.args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return ProcessResult {
                exit_code: -1,
                stdout: String::new(),
                stderr: format!("Không thể khởi chạy {}: {}", resolved, e),
            };
        }
    };

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(bool, String)>();

    if let Some(out) = stdout_pipe {
        let tx_out = tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(out).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = tx_out.send((false, line));
            }
        });
    }
    if let Some(err) = stderr_pipe {
        let tx_err = tx.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(err).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = tx_err.send((true, line));
            }
        });
    }
    drop(tx);

    let mut stdout_acc = String::new();
    let mut stderr_acc = String::new();

    let wait_future = async {
        while let Some((is_err, line)) = rx.recv().await {
            if is_err {
                if !stderr_acc.is_empty() {
                    stderr_acc.push('\n');
                }
                stderr_acc.push_str(&line);
                if !is_clixml_noise(&line) {
                    on_line(format!("[ERR] {}", line));
                }
            } else {
                if !stdout_acc.is_empty() {
                    stdout_acc.push('\n');
                }
                stdout_acc.push_str(&line);
                if !is_clixml_noise(&line) {
                    on_line(line);
                }
            }
        }
        child.wait().await
    };

    match tokio::time::timeout(timeout, wait_future).await {
        Ok(Ok(status)) => ProcessResult {
            exit_code: status.code().unwrap_or(-1),
            stdout: stdout_acc,
            stderr: clean_powershell_clixml_error(&stderr_acc),
        },
        Ok(Err(e)) => ProcessResult {
            exit_code: -1,
            stdout: stdout_acc,
            stderr: format!("Lỗi chờ tiến trình: {}", e),
        },
        Err(_) => {
            let _ = child.kill().await;
            ProcessResult {
                exit_code: -2,
                stdout: stdout_acc,
                stderr: format!("Quá thời gian thực thi ({} giây).", timeout.as_secs()),
            }
        }
    }
}

/// Chạy script PowerShell bằng `-EncodedCommand` (UTF-8 output, không bị lỗi dấu ngoặc/tiếng Việt).
pub async fn run_powershell<F>(script: &str, on_line: F, timeout: Duration) -> ProcessResult
where
    F: FnMut(String) + Send,
{
    let full = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8; $ProgressPreference = 'SilentlyContinue'\r\n{}",
        script
    );
    let encoded = encode_powershell_utf16le_base64(&full);
    run_process(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ],
        on_line,
        timeout,
    )
    .await
}
