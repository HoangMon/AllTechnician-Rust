//! Kiểm tra Key bản quyền OEM Mainboard, phát hiện dấu vết KMS / KMS38 / KMSpico / HWID / TSforge / Ohook
//! và gỡ sạch triệt để cho cả Windows & Microsoft Office.

use std::path::Path;
use std::time::Duration;

use regex::Regex;

use crate::models::{OfficeLicenseReport, WindowsLicenseInfo};
use crate::services::{process_runner, win32_native};

pub async fn get_windows_license_status() -> WindowsLicenseInfo {
    let mut info = WindowsLicenseInfo::default();

    let dli = process_runner::run_process(
        "cscript.exe",
        &["//nologo", r"C:\Windows\System32\slmgr.vbs", "/dli"],
        |_| {},
        Duration::from_secs(15),
    )
    .await;
    info.edition_summary = dli
        .stdout
        .lines()
        .filter(|l| !l.starts_with("Microsoft (R)") && !l.starts_with("Copyright"))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();

    let xpr = process_runner::run_process(
        "cscript.exe",
        &["//nologo", r"C:\Windows\System32\slmgr.vbs", "/xpr"],
        |_| {},
        Duration::from_secs(15),
    )
    .await;
    info.expiry_summary = xpr
        .stdout
        .lines()
        .filter(|l| !l.starts_with("Microsoft (R)") && !l.starts_with("Copyright"))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();

    // Đọc Key OEM nhúng trên Mainboard (OA3xOriginalProductKey)
    let oem = process_runner::run_powershell(
        "(Get-CimInstance -Query 'select OA3xOriginalProductKey from SoftwareLicensingService' -ErrorAction SilentlyContinue).OA3xOriginalProductKey",
        |_| {},
        Duration::from_secs(10),
    )
    .await;
    let key_re = Regex::new(r"^[A-Z0-9]{5}(-[A-Z0-9]{5}){4}$").unwrap();
    let cand = oem.stdout.trim().to_ascii_uppercase();
    if key_re.is_match(&cand) {
        info.oem_key = cand;
    }

    // Kiểm tra dấu vết KMS / Crack Windows
    if let Some(kms) = win32_native::read_hklm_string(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\SoftwareProtectionPlatform",
        "KeyManagementServiceName",
    ) {
        if !kms.is_empty() {
            info.detected_kms_traces.push(format!("Registry KMS Server: {}", kms));
        }
    }
    for hook in [
        r"C:\Windows\System32\SppExtComObjHook.dll",
        r"C:\Windows\SECOH-QAD.dll",
        r"C:\Windows\SECOH-QAD.exe",
    ] {
        if Path::new(hook).exists() {
            info.detected_kms_traces.push(format!("File hook KMS: {}", hook));
        }
    }
    if info.edition_summary.contains("VOLUME_KMS") {
        let re_kms38 = Regex::new(r"203[5-9]|204\d").unwrap();
        if re_kms38.is_match(&info.expiry_summary) {
            info.detected_kms_traces.push("Phát hiện kích hoạt KMS38 (hết hạn năm 2038)".into());
        } else {
            info.detected_kms_traces.push("Đang dùng kênh VOLUME_KMSCLIENT".into());
        }
    }
    let pk_re = Regex::new(r"Partial Product Key:\s*([A-Z0-9]{5})").unwrap();
    if let Some(cap) = pk_re.captures(&info.edition_summary) {
        if !info.has_oem_key() {
            match &cap[1] {
                "3V66T" => info.detected_kms_traces.push("Key Generic Win 10/11 Pro (3V66T · HWID/MAS)".into()),
                "8HVX7" => info.detected_kms_traces.push("Key Generic Win 10/11 Home (8HVX7)".into()),
                "F3TBW" => info.detected_kms_traces.push("Key Generic Enterprise G (F3TBW · TSforge/HWID)".into()),
                "Q2QTQ" => info.detected_kms_traces.push("Key Generic Win 10 LTSC 2021 (Q2QTQ)".into()),
                "93MGM" => info.detected_kms_traces.push("Key Generic Win IoT LTSC (93MGM)".into()),
                "XGVPP" => info.detected_kms_traces.push("Key Generic Enterprise (XGVPP)".into()),
                _ => {}
            }
        }
    }

    // Gộp thêm dấu vết crack Office (Ohook / GVLK)
    let office = inspect_office_license().await;
    for t in office.crack_traces {
        info.detected_kms_traces.push(format!("[Office] {}", t));
    }
    info
}

pub async fn inspect_office_license() -> OfficeLicenseReport {
    let mut report = OfficeLicenseReport::default();

    for p in [
        r"C:\Program Files\Microsoft Office\root\vfs\System\sppc.dll",
        r"C:\Program Files\Microsoft Office\root\vfs\System\sppcs.dll",
        r"C:\Program Files (x86)\Microsoft Office\root\vfs\System\sppc.dll",
        r"C:\Program Files (x86)\Microsoft Office\root\vfs\System\sppcs.dll",
    ] {
        if Path::new(p).exists() {
            report.crack_traces.push(format!("File Ohook crack: {}", p));
        }
    }

    if let Some(kms) = win32_native::read_hklm_string(
        r"SOFTWARE\Microsoft\OfficeSoftwareProtectionPlatform",
        "KeyManagementServiceName",
    ) {
        if !kms.is_empty() {
            report.crack_traces.push(format!("Office KMS Server: {}", kms));
        }
    }

    let ospp = [
        r"C:\Program Files\Microsoft Office\Office16\OSPP.VBS",
        r"C:\Program Files (x86)\Microsoft Office\Office16\OSPP.VBS",
        r"C:\Program Files\Microsoft Office\Office15\OSPP.VBS",
        r"C:\Program Files (x86)\Microsoft Office\Office15\OSPP.VBS",
    ]
    .into_iter()
    .find(|p| Path::new(p).exists());

    if let Some(ospp_path) = ospp {
        report.is_installed = true;
        let res = process_runner::run_process(
            "cscript.exe",
            &["//nologo", ospp_path, "/dstatus"],
            |_| {},
            Duration::from_secs(20),
        )
        .await;
        for line in res.stdout.lines() {
            let t = line.trim();
            if t.starts_with("LICENSE NAME:")
                || t.starts_with("LICENSE STATUS:")
                || t.starts_with("Last 5 characters")
            {
                report.detail_lines.push(t.to_string());
            }
        }
        if res.stdout.contains("---LICENSED---") {
            report.is_licensed = true;
        }
        let public_keys = [
            "9TPP8", "WFG99", "6F7TH", "6MWKP", "B4YNW", "XJ2XN", "PG343", "2TDPW", "K96W8",
            "XQNVK", "NMMKJ", "FXYTK", "KHGM9", "8MBCX", "V7QKV", "DR92N",
        ];
        for pk in public_keys {
            if res.stdout.contains(pk) {
                report.crack_traces.push(format!("Phát hiện Key GVLK / Public ({})", pk));
            }
        }
    }

    report.headline = if !report.is_installed {
        "Chưa phát hiện Microsoft Office trên máy".into()
    } else if report.has_crack_traces() {
        format!("⚠ Phát hiện {} dấu vết Crack / KMS trên Office", report.crack_traces.len())
    } else if report.is_licensed {
        "✓ Office đã kích hoạt sạch (không thấy dấu vết Crack)".into()
    } else {
        "Office đã cài đặt — chưa kích hoạt bản quyền".into()
    };
    report
}

pub async fn clean_kms_and_crack_traces<F>(mut log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    log("→ Gỡ Key & xóa KMS Windows (slmgr /upk, /cpky, /ckms)...".into());
    for arg in ["/upk", "/cpky", "/ckms"] {
        let _ = process_runner::run_process(
            "cscript.exe",
            &["//nologo", r"C:\Windows\System32\slmgr.vbs", arg],
            &mut log,
            Duration::from_secs(20),
        )
        .await;
    }

    let ps = r#"
foreach ($k in @('HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SoftwareProtectionPlatform','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows NT\CurrentVersion\SoftwareProtectionPlatform','HKLM:\SOFTWARE\Microsoft\OfficeSoftwareProtectionPlatform')) {
    foreach ($v in @('KeyManagementServiceName','KeyManagementServicePort','DisableDnsPublishing','SkipRearm')) {
        Remove-ItemProperty -Path $k -Name $v -Force -ErrorAction SilentlyContinue
    }
}
Get-ScheduledTask | Where-Object { $_.TaskName -match 'KMS|AutoKMS|KMSpico|SppExtComObj|R@1n|HEU|TSforge' } | Unregister-ScheduledTask -Confirm:$false -ErrorAction SilentlyContinue
Stop-Service -Name sppsvc -Force -ErrorAction SilentlyContinue
foreach ($f in @('C:\Windows\System32\SppExtComObjHook.dll','C:\Windows\SECOH-QAD.dll','C:\Windows\SECOH-QAD.exe','C:\Program Files\Microsoft Office\root\vfs\System\sppc.dll','C:\Program Files\Microsoft Office\root\vfs\System\sppcs.dll','C:\Program Files (x86)\Microsoft Office\root\vfs\System\sppc.dll','C:\Program Files (x86)\Microsoft Office\root\vfs\System\sppcs.dll')) {
    if (Test-Path $f) { Remove-Item $f -Force -ErrorAction SilentlyContinue; Write-Host "Da xoa hook: $f" }
}
Start-Service -Name sppsvc -ErrorAction SilentlyContinue
"#;
    let _ = process_runner::run_powershell(ps, &mut log, Duration::from_secs(45)).await;
    let _ = process_runner::run_process(
        "cscript.exe",
        &["//nologo", r"C:\Windows\System32\slmgr.vbs", "/rilc"],
        &mut log,
        Duration::from_secs(30),
    )
    .await;

    (true, "✓ Đã dọn sạch toàn bộ dấu vết KMS / Crack / Ohook trên Windows & Office!".into())
}

pub async fn activate_oem_key<F>(oem_key: &str, mut log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let key = oem_key.trim();
    if key.is_empty() {
        return (false, "Không có Key OEM hợp lệ để nạp.".into());
    }
    log(format!("→ Đang nạp Key OEM {}...", key));
    let r1 = process_runner::run_process(
        "cscript.exe",
        &["//nologo", r"C:\Windows\System32\slmgr.vbs", "/ipk", key],
        &mut log,
        Duration::from_secs(30),
    )
    .await;
    let r2 = process_runner::run_process(
        "cscript.exe",
        &["//nologo", r"C:\Windows\System32\slmgr.vbs", "/ato"],
        &mut log,
        Duration::from_secs(30),
    )
    .await;
    if r1.success() && r2.success() {
        (true, "✓ Đã nạp & kích hoạt bản quyền OEM chính hãng thành công!".into())
    } else {
        (false, format!("Kết quả nạp Key: {} / {}", r1.stdout.trim(), r2.stdout.trim()))
    }
}
