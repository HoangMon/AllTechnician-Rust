//! Quét trạng thái BitLocker, giải mã / tắt BitLocker và xuất Recovery Key.

use std::fs;
use std::path::Path;
use std::time::Duration;

use regex::Regex;

use crate::models::BitLockerVolumeInfo;
use crate::services::{process_runner, win32_native};

fn extract_field(field: &str, block: &str) -> String {
    let pat = format!(r"(?im)^\s*{}\s*:\s*(.+)$", regex::escape(field));
    Regex::new(&pat)
        .ok()
        .and_then(|re| re.captures(block))
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().trim().to_string())
        .unwrap_or_default()
}

pub async fn get_bitlocker_volumes() -> Vec<BitLockerVolumeInfo> {
    let res = process_runner::run_process("manage-bde.exe", &["-status"], |_| {}, Duration::from_secs(15)).await;
    let vol_re = Regex::new(r"(?i)Volume\s+([A-Z]:)\s*(?:\[(.*?)\])?").unwrap();

    let mut list = Vec::new();
    let mut starts: Vec<usize> = vol_re.find_iter(&res.stdout).map(|m| m.start()).collect();
    starts.push(res.stdout.len());

    for win in starts.windows(2) {
        let block = &res.stdout[win[0]..win[1]];
        if let Some(cap) = vol_re.captures(block) {
            let dl = cap[1].to_ascii_uppercase();
            let label = cap.get(2).map(|m| m.as_str().trim().to_string()).unwrap_or_default();
            let conv = extract_field("Conversion Status", block);
            let pct = extract_field("Percentage Encrypted", block);
            let prot = extract_field("Protection Status", block);
            let meth = extract_field("Encryption Method", block);
            let lock = extract_field("Lock Status", block);

            let is_enc = prot.to_ascii_lowercase().contains("protection on")
                || conv.to_ascii_lowercase().contains("encrypted")
                || conv.to_ascii_lowercase().contains("in progress")
                || (!pct.is_empty() && !pct.starts_with("0.0%") && !pct.starts_with("0%"));

            list.push(BitLockerVolumeInfo {
                drive_letter: dl,
                label,
                conversion_status: if conv.is_empty() { "Không rõ".into() } else { conv },
                percentage_encrypted: if pct.is_empty() { "0%".into() } else { pct },
                protection_status: if prot.is_empty() { "Protection Off".into() } else { prot },
                encryption_method: if meth.is_empty() { "None".into() } else { meth },
                lock_status: if lock.is_empty() { "Unlocked".into() } else { lock },
                is_encrypted_or_protected: is_enc,
            });
        }
    }

    if list.is_empty() {
        for (dl, label, _, _, _) in win32_native::list_fixed_drives() {
            list.push(BitLockerVolumeInfo {
                drive_letter: dl,
                label,
                conversion_status: "Fully Decrypted".into(),
                percentage_encrypted: "0.0%".into(),
                protection_status: "Protection Off".into(),
                encryption_method: "None".into(),
                lock_status: "Unlocked".into(),
                is_encrypted_or_protected: false,
            });
        }
    }
    list
}

pub async fn enable_bitlocker<F>(drive_letter: &str, mut log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    log(format!("[*] Đang bật mã hóa BitLocker (kèm Recovery Password) cho ổ {}...", drive_letter));
    let res = process_runner::run_process(
        "manage-bde.exe",
        &["-on", drive_letter, "-RecoveryPassword", "-SkipHardwareTest"],
        &mut log,
        Duration::from_secs(45),
    )
    .await;
    if res.success() {
        (
            true,
            format!(
                "✓ Đã bật mã hóa BitLocker cho ổ {}!\nHãy sao lưu ngay mã Recovery Key vừa hiện trong Nhật Ký hoặc bấm '💾 Xuất Recovery Key (.txt)'.",
                drive_letter
            ),
        )
    } else {
        let err_detail = if res.stderr.trim().is_empty() {
            res.stdout.trim()
        } else {
            res.stderr.trim()
        };
        (false, format!("Lỗi bật BitLocker ổ {}: {}", drive_letter, err_detail))
    }
}

pub async fn disable_bitlocker<F>(drive_letter: &str, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let res = process_runner::run_process("manage-bde.exe", &["-off", drive_letter], log, Duration::from_secs(30)).await;
    if res.success() {
        (true, format!("✓ Đã gửi lệnh giải mã / tắt BitLocker cho ổ {}! Chờ tiến trình chạy nền hoàn tất.", drive_letter))
    } else {
        (false, format!("Lỗi tắt BitLocker ổ {}: {}", drive_letter, res.stderr))
    }
}

pub async fn export_recovery_key<F>(drive_letter: &str, save_path: &Path, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let res = process_runner::run_process(
        "manage-bde.exe",
        &["-protectors", "-get", drive_letter],
        log,
        Duration::from_secs(20),
    )
    .await;
    if res.stdout.trim().is_empty() {
        return (false, format!("Không lấy được Recovery Key cho ổ {}: {}", drive_letter, res.stderr));
    }
    match fs::write(save_path, res.stdout.as_bytes()) {
        Ok(()) => (true, format!("✓ Đã xuất BitLocker Recovery Key lưu tại:\n{}", save_path.display())),
        Err(e) => (false, format!("Lỗi lưu file Recovery Key: {}", e)),
    }
}
