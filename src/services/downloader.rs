//! Trình tải file đa luồng tốc độ cao kiểu IDM (8 luồng HTTP Range, buffer 256 KiB, EWMA speed, tự retry)
//! kèm bộ giải mã link `fido://`, `archive-item://` và Google Drive.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use futures_util::StreamExt;
use regex::Regex;
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, RANGE, USER_AGENT};

use crate::models::{DownloadProgressInfo, MirrorProbeResult};
use crate::services::process_runner;

const DEFAULT_THREADS: usize = 8;
const MULTI_THREAD_THRESHOLD: u64 = 16 * 1024 * 1024; // 16 MiB
const CHROME_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

pub fn build_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::limited(10))
        .user_agent(CHROME_UA)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

pub fn is_fido_url(url: &str) -> bool {
    url.trim().to_ascii_lowercase().starts_with("fido://")
}

pub fn is_archive_item_url(url: &str) -> bool {
    url.trim()
        .to_ascii_lowercase()
        .starts_with("archive-item://")
}

pub fn normalize_google_drive_url(url: &str) -> String {
    let re1 = Regex::new(r"drive\.google\.com/file/d/([a-zA-Z0-9_-]+)").unwrap();
    if let Some(cap) = re1.captures(url) {
        return format!(
            "https://drive.usercontent.google.com/download?id={}&export=download&confirm=t",
            &cap[1]
        );
    }
    let re2 = Regex::new(r"drive\.google\.com/open\?id=([a-zA-Z0-9_-]+)").unwrap();
    if let Some(cap) = re2.captures(url) {
        return format!(
            "https://drive.usercontent.google.com/download?id={}&export=download&confirm=t",
            &cap[1]
        );
    }
    url.to_string()
}

/// Giải mã `archive-item://<item_id>|<regex>` sang link tải `.iso` trực tiếp từ Internet Archive.
pub async fn resolve_archive_item_url(url: &str) -> Result<String> {
    let stripped = url
        .trim()
        .strip_prefix("archive-item://")
        .or_else(|| url.trim().strip_prefix("ARCHIVE-ITEM://"))
        .unwrap_or(url);
    let mut parts = stripped.splitn(2, '|');
    let item_id = parts.next().unwrap_or("").trim();
    let pattern = parts
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(r"\.iso$");

    let client = build_http_client();
    let meta_url = format!("https://archive.org/metadata/{}", item_id);
    let json: serde_json::Value = client
        .get(&meta_url)
        .timeout(Duration::from_secs(30))
        .send()
        .await?
        .json()
        .await?;

    let re = Regex::new(&format!("(?i){}", pattern))
        .unwrap_or_else(|_| Regex::new(r"(?i)\.iso$").unwrap());

    let mut first_iso: Option<String> = None;
    if let Some(files) = json["files"].as_array() {
        for f in files {
            if let Some(name) = f["name"].as_str() {
                if name.to_ascii_lowercase().ends_with(".iso") {
                    if first_iso.is_none() {
                        first_iso = Some(name.to_string());
                    }
                    if re.is_match(name) {
                        let encoded = urlencoding_path_segment(name);
                        return Ok(format!(
                            "https://archive.org/download/{}/{}",
                            item_id, encoded
                        ));
                    }
                }
            }
        }
    }
    if let Some(name) = first_iso {
        let encoded = urlencoding_path_segment(&name);
        return Ok(format!(
            "https://archive.org/download/{}/{}",
            item_id, encoded
        ));
    }
    Err(anyhow!(
        "Không tìm thấy file ISO trong kho lưu trữ archive.org/{}",
        item_id
    ))
}

fn urlencoding_path_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// Giải mã `fido://...` thông qua script `Fido.ps1` (cache 7 ngày trong `Tools\Fido.ps1`).
pub async fn resolve_fido_url(fido_uri: &str, tools_dir: &Path) -> Result<String> {
    let mut args = fido_uri
        .trim()
        .strip_prefix("fido://")
        .or_else(|| fido_uri.trim().strip_prefix("FIDO://"))
        .unwrap_or(fido_uri)
        .trim()
        .to_string();
    if !args.to_ascii_lowercase().contains("-geturl") {
        args.push_str(" -GetUrl");
    }

    fs::create_dir_all(tools_dir)?;
    let fido_path = tools_dir.join("Fido.ps1");

    let need_download = match fs::metadata(&fido_path) {
        Ok(m) => {
            let too_small = m.len() < 5000;
            let too_old = m
                .modified()
                .ok()
                .and_then(|t| t.elapsed().ok())
                .map(|d| d > Duration::from_secs(7 * 86400))
                .unwrap_or(true);
            too_small || too_old
        }
        Err(_) => true,
    };

    if need_download {
        let client = build_http_client();
        let text = client
            .get("https://raw.githubusercontent.com/pbatard/Fido/master/Fido.ps1")
            .timeout(Duration::from_secs(30))
            .send()
            .await?
            .text()
            .await?;
        let clean = text.trim_start_matches('\u{feff}');
        fs::write(&fido_path, clean.as_bytes())?;
    }

    let script = format!(
        "& '{}' {}",
        fido_path.to_string_lossy().replace('\'', "''"),
        args
    );
    let res = process_runner::run_powershell(&script, |_| {}, Duration::from_secs(45)).await;
    let combined = format!("{}\n{}", res.stdout, res.stderr);

    let re_iso = Regex::new(r#"(?i)https://[^\s"'<>]+\.iso[^\s"'<>]*"#).unwrap();
    if let Some(m) = re_iso.find(&combined) {
        return Ok(m.as_str().to_string());
    }
    let re_ms = Regex::new(r#"(?i)https://software[^\s"'<>]+"#).unwrap();
    if let Some(m) = re_ms.find(&combined) {
        return Ok(m.as_str().to_string());
    }
    if combined.contains("Sentinel") || combined.contains("715-123130") {
        return Err(anyhow!(
            "Microsoft Sentinel đang giới hạn IP tạm thời (mã 715-123130). Vui lòng chọn Mirror dự phòng (Internet Archive Direct) hoặc thử lại sau!"
        ));
    }
    Err(anyhow!(
        "Không lấy được link tải từ Microsoft Fido: {}",
        res.stderr.trim()
    ))
}

/// Kiểm tra tình trạng link mirror (`Range: bytes=0-0`), đo ping và kiểm tra hỗ trợ tải 8 luồng.
pub async fn probe_mirror(url: &str, tools_dir: &Path) -> MirrorProbeResult {
    let start = Instant::now();
    let resolved = match resolve_any_url(url, tools_dir).await {
        Ok(u) => u,
        Err(e) => {
            return MirrorProbeResult {
                is_reachable: false,
                elapsed_ms: start.elapsed().as_millis() as u64,
                total_bytes: None,
                supports_multi_thread: false,
                message: format!("✗ Lỗi giải mã link: {}", e),
            };
        }
    };

    let client = build_http_client();
    let resp = match client
        .get(&resolved)
        .header(RANGE, "bytes=0-0")
        .header(USER_AGENT, CHROME_UA)
        .timeout(Duration::from_secs(20))
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            return MirrorProbeResult {
                is_reachable: false,
                elapsed_ms: start.elapsed().as_millis() as u64,
                total_bytes: None,
                supports_multi_thread: false,
                message: format!("✗ Lỗi kết nối: {}", e),
            };
        }
    };

    let elapsed_ms = start.elapsed().as_millis() as u64;
    let status = resp.status();
    if !status.is_success() && status.as_u16() != 206 {
        return MirrorProbeResult {
            is_reachable: false,
            elapsed_ms,
            total_bytes: None,
            supports_multi_thread: false,
            message: format!("HTTP {} ({})", status.as_u16(), status.canonical_reason().unwrap_or("")),
        };
    }

    let (supports_mt, total_bytes) = parse_range_and_length(&resp);
    let size_text = total_bytes
        .map(|b| format!("{:.2} GB", b as f64 / 1_073_741_824.0))
        .unwrap_or_else(|| "Không rõ dung lượng".to_string());
    let mode_text = if supports_mt {
        "Hỗ trợ 8 luồng IDM ⚡"
    } else {
        "1 luồng tiêu chuẩn"
    };

    MirrorProbeResult {
        is_reachable: true,
        elapsed_ms,
        total_bytes,
        supports_multi_thread: supports_mt,
        message: format!(
            "✓ Link SỐNG · Ping {} ms · {} · {}",
            elapsed_ms, size_text, mode_text
        ),
    }
}

pub async fn resolve_any_url(raw_url: &str, tools_dir: &Path) -> Result<String> {
    let trimmed = raw_url.trim();
    if is_fido_url(trimmed) {
        resolve_fido_url(trimmed, tools_dir).await
    } else if is_archive_item_url(trimmed) {
        resolve_archive_item_url(trimmed).await
    } else {
        Ok(normalize_google_drive_url(trimmed))
    }
}

fn parse_range_and_length(resp: &reqwest::Response) -> (bool, Option<u64>) {
    if resp.status().as_u16() == 206 {
        if let Some(cr) = resp.headers().get(CONTENT_RANGE).and_then(|v| v.to_str().ok()) {
            if let Some(total_str) = cr.split('/').nth(1) {
                if let Ok(total) = total_str.trim().parse::<u64>() {
                    if total > 0 {
                        return (true, Some(total));
                    }
                }
            }
        }
    }
    let len = resp
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok());
    (false, len)
}

fn resolve_safe_filename(preferred: Option<&str>, content_disp: Option<&str>, final_url: &str) -> String {
    let candidate = preferred
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .or_else(|| {
            content_disp.and_then(|cd| {
                let re = Regex::new(r#"filename\*?=(?:UTF-8'')?"?([^";\r\n]+)"?"#).ok()?;
                re.captures(cd).and_then(|c| c.get(1)).map(|m| m.as_str().trim().to_string())
            })
        })
        .or_else(|| {
            url::Url::parse(final_url)
                .ok()
                .and_then(|u| u.path_segments()?.last().map(String::from))
                .filter(|s| s.contains('.'))
        })
        .unwrap_or_else(|| {
            format!(
                "AllTechnician_Windows_{}.iso",
                chrono::Local::now().format("%Y%m%d_%H%M%S")
            )
        });

    let sanitized: String = candidate
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect();
    if sanitized.contains('.') {
        sanitized
    } else {
        format!("{}.iso", sanitized)
    }
}

fn format_eta(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 || seconds > 86400.0 {
        return "--:--".to_string();
    }
    let total = seconds as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{:02}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}

/// Tải file đa luồng (8 luồng HTTP Range nếu server hỗ trợ và file >= 16 MiB) với nút Hủy an toàn.
pub async fn download_file<F>(
    raw_url: &str,
    dest_folder: &Path,
    preferred_name: Option<&str>,
    tools_dir: &Path,
    cancel_flag: Arc<AtomicBool>,
    on_progress: F,
) -> Result<PathBuf>
where
    F: Fn(DownloadProgressInfo) + Send + Sync + 'static,
{
    fs::create_dir_all(dest_folder)?;
    let on_progress = Arc::new(on_progress);

    on_progress(DownloadProgressInfo {
        bytes_received: 0,
        total_bytes: None,
        speed_mbps: 0.0,
        percent: 0.0,
        status_text: "Đang phân giải đường dẫn & kết nối máy chủ...".to_string(),
    });

    let resolved_url = resolve_any_url(raw_url, tools_dir).await?;
    let client = build_http_client();

    let probe = client
        .get(&resolved_url)
        .header(RANGE, "bytes=0-0")
        .send()
        .await?;
    if !probe.status().is_success() && probe.status().as_u16() != 206 {
        return Err(anyhow!("Máy chủ trả về HTTP {}", probe.status()));
    }

    let final_url = probe.url().to_string();
    let cd = probe
        .headers()
        .get(CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .map(String::from);
    let (supports_range, total_bytes) = parse_range_and_length(&probe);
    drop(probe);

    let file_name = resolve_safe_filename(preferred_name, cd.as_deref(), &final_url);
    let final_path = dest_folder.join(&file_name);
    let temp_path = dest_folder.join(format!("{}.downloading", file_name));

    if supports_range && total_bytes.unwrap_or(0) >= MULTI_THREAD_THRESHOLD {
        download_multi_threaded(
            &client,
            &final_url,
            &temp_path,
            &file_name,
            total_bytes.unwrap(),
            DEFAULT_THREADS,
            cancel_flag.clone(),
            on_progress.clone(),
        )
        .await?;
    } else {
        download_single_stream(
            &client,
            &final_url,
            &temp_path,
            &file_name,
            total_bytes,
            cancel_flag.clone(),
            on_progress.clone(),
        )
        .await?;
    }

    if cancel_flag.load(Ordering::Relaxed) {
        let _ = fs::remove_file(&temp_path);
        return Err(anyhow!("Người dùng đã hủy tải xuống."));
    }

    if final_path.exists() {
        let _ = fs::remove_file(&final_path);
    }
    fs::rename(&temp_path, &final_path)?;

    let final_size = fs::metadata(&final_path).map(|m| m.len()).unwrap_or(0);
    on_progress(DownloadProgressInfo {
        bytes_received: final_size,
        total_bytes: Some(final_size),
        speed_mbps: 0.0,
        percent: 100.0,
        status_text: format!("✓ Tải hoàn tất: {}", final_path.display()),
    });
    Ok(final_path)
}

#[allow(clippy::too_many_arguments)]
async fn download_multi_threaded(
    client: &reqwest::Client,
    url: &str,
    temp_path: &Path,
    display_name: &str,
    total_bytes: u64,
    threads: usize,
    cancel_flag: Arc<AtomicBool>,
    on_progress: Arc<dyn Fn(DownloadProgressInfo) + Send + Sync>,
) -> Result<()> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(temp_path)?;
    file.set_len(total_bytes)?;
    let shared_file = Arc::new(file);

    let received = Arc::new(AtomicU64::new(0));
    let done = Arc::new(AtomicBool::new(false));

    // Background 250ms EWMA speed reporter
    let rep_received = received.clone();
    let rep_done = done.clone();
    let rep_cb = on_progress.clone();
    let rep_name = display_name.to_string();
    let reporter = tokio::spawn(async move {
        let start = Instant::now();
        let mut last_bytes: u64 = 0;
        let mut last_tick = Instant::now();
        while !rep_done.load(Ordering::Relaxed) {
            tokio::time::sleep(Duration::from_millis(250)).await;
            let cur = rep_received.load(Ordering::Relaxed);
            let elapsed = start.elapsed().as_secs_f64().max(0.1);
            let dt = last_tick.elapsed().as_secs_f64();
            let avg_mbps = (cur as f64 / 1_048_576.0) / elapsed;
            let inst_mbps = if dt > 0.05 {
                ((cur.saturating_sub(last_bytes)) as f64 / 1_048_576.0) / dt
            } else {
                avg_mbps
            };
            let smoothed = inst_mbps * 0.6 + avg_mbps * 0.4;
            let remain = total_bytes.saturating_sub(cur) as f64;
            let eta = if smoothed > 0.05 {
                format_eta(remain / (smoothed * 1_048_576.0))
            } else {
                "--:--".to_string()
            };
            let pct = ((cur as f64 / total_bytes as f64) * 100.0).clamp(0.0, 100.0) as f32;
            rep_cb(DownloadProgressInfo {
                bytes_received: cur,
                total_bytes: Some(total_bytes),
                speed_mbps: smoothed,
                percent: pct,
                status_text: format!(
                    "⚡ [{} luồng IDM] {}: {:.0} MB / {:.0} MB ({:.1} MB/s · Còn {})",
                    threads,
                    rep_name,
                    cur as f64 / 1_048_576.0,
                    total_bytes as f64 / 1_048_576.0,
                    smoothed,
                    eta
                ),
            });
            last_bytes = cur;
            last_tick = Instant::now();
        }
    });

    let chunk_size = total_bytes / threads as u64;
    let mut handles = Vec::with_capacity(threads);

    for i in 0..threads {
        let start = i as u64 * chunk_size;
        let end = if i == threads - 1 {
            total_bytes - 1
        } else {
            (i as u64 + 1) * chunk_size - 1
        };
        let client_c = client.clone();
        let url_c = url.to_string();
        let file_c = shared_file.clone();
        let recv_c = received.clone();
        let cancel_c = cancel_flag.clone();

        handles.push(tokio::spawn(async move {
            let mut cursor = start;
            for attempt in 1..=4u64 {
                if cursor > end || cancel_c.load(Ordering::Relaxed) {
                    break;
                }
                let range_hdr = format!("bytes={}-{}", cursor, end);
                let resp_res = client_c.get(&url_c).header(RANGE, range_hdr).send().await;
                let mut stream = match resp_res {
                    Ok(r) if r.status().is_success() || r.status().as_u16() == 206 => {
                        r.bytes_stream()
                    }
                    _ => {
                        if attempt < 4 {
                            tokio::time::sleep(Duration::from_millis(500 * attempt)).await;
                        }
                        continue;
                    }
                };

                while let Some(chunk_res) = stream.next().await {
                    if cancel_c.load(Ordering::Relaxed) {
                        return Ok(());
                    }
                    match chunk_res {
                        Ok(chunk) => {
                            let remain = (end - cursor + 1) as usize;
                            let to_write = chunk.len().min(remain);
                            if to_write > 0 {
                                write_at(&file_c, cursor, &chunk[..to_write])?;
                                cursor += to_write as u64;
                                recv_c.fetch_add(to_write as u64, Ordering::Relaxed);
                            }
                            if cursor > end {
                                break;
                            }
                        }
                        Err(_) => {
                            if attempt < 4 {
                                tokio::time::sleep(Duration::from_millis(500 * attempt)).await;
                            }
                            break;
                        }
                    }
                }
            }
            if !cancel_c.load(Ordering::Relaxed) && cursor <= end {
                return Err(anyhow!(
                    "Luồng tải #{} bị ngắt trước khi hoàn tất phân đoạn.",
                    i + 1
                ));
            }
            Ok::<(), anyhow::Error>(())
        }));
    }

    let mut first_err: Option<anyhow::Error> = None;
    for h in handles {
        match h.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
            Err(e) => {
                if first_err.is_none() {
                    first_err = Some(anyhow!("Lỗi luồng tải: {}", e));
                }
            }
        }
    }

    done.store(true, Ordering::Relaxed);
    let _ = reporter.await;

    if let Some(e) = first_err {
        return Err(e);
    }
    Ok(())
}

#[cfg(windows)]
fn write_at(file: &std::fs::File, offset: u64, mut buf: &[u8]) -> Result<()> {
    use std::os::windows::fs::FileExt;
    let mut pos = offset;
    while !buf.is_empty() {
        let n = file.seek_write(buf, pos)?;
        if n == 0 {
            return Err(anyhow!("Không thể ghi dữ liệu xuống ổ đĩa (0 bytes written)."));
        }
        pos += n as u64;
        buf = &buf[n..];
    }
    Ok(())
}

async fn download_single_stream(
    client: &reqwest::Client,
    url: &str,
    temp_path: &Path,
    display_name: &str,
    total_bytes: Option<u64>,
    cancel_flag: Arc<AtomicBool>,
    on_progress: Arc<dyn Fn(DownloadProgressInfo) + Send + Sync>,
) -> Result<()> {
    let resp = client.get(url).send().await?;
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(temp_path)?;
    let mut stream = resp.bytes_stream();
    let start = Instant::now();
    let mut last_report = Instant::now();
    let mut received: u64 = 0;

    while let Some(chunk_res) = stream.next().await {
        if cancel_flag.load(Ordering::Relaxed) {
            return Ok(());
        }
        let chunk = chunk_res?;
        file.write_all(&chunk)?;
        received += chunk.len() as u64;

        if last_report.elapsed() >= Duration::from_millis(250) {
            let elapsed = start.elapsed().as_secs_f64().max(0.1);
            let mbps = (received as f64 / 1_048_576.0) / elapsed;
            let pct = total_bytes
                .filter(|&t| t > 0)
                .map(|t| ((received as f64 / t as f64) * 100.0).clamp(0.0, 100.0) as f32)
                .unwrap_or(0.0);
            let tot_str = total_bytes
                .map(|t| format!("{:.0} MB", t as f64 / 1_048_576.0))
                .unwrap_or_else(|| "không rõ".to_string());
            on_progress(DownloadProgressInfo {
                bytes_received: received,
                total_bytes,
                speed_mbps: mbps,
                percent: pct,
                status_text: format!(
                    "[1 luồng] {}: {:.0} MB / {} ({:.1} MB/s)",
                    display_name,
                    received as f64 / 1_048_576.0,
                    tot_str,
                    mbps
                ),
            });
            last_report = Instant::now();
        }
    }
    file.flush()?;
    Ok(())
}
