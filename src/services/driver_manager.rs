//! Quản lý Driver: Quét thiếu Driver PnP, Tự cài Driver WHQL từ Windows Update,
//! Sao lưu toàn bộ Driver bằng DISM, Cài Driver INF bằng PnPUtil, và tra cứu Microsoft Update Catalog.

use std::path::Path;
use std::time::Duration;

use regex::Regex;

use crate::models::{HardwareDeviceInfo, MsCatalogDriverItem};
use crate::services::{downloader, process_runner};

fn map_device_group(class_name: &str) -> &'static str {
    match class_name.to_ascii_lowercase().as_str() {
        "net" => "Mạng Wi-Fi & LAN",
        "display" => "Card Màn Hình (GPU)",
        "media" | "audioendpoint" => "Âm Thanh (Audio)",
        "usb" | "image" | "camera" => "USB & Camera",
        "bluetooth" => "Bluetooth",
        "mouse" | "keyboard" | "hidclass" | "biometric" => "Chuột, Phím & Vân Tay",
        "ports" => "Cổng COM / LPT",
        "unknown" | "" => "Thiết bị Chưa Nhận (Unknown)",
        _ => "Chipset & Hệ thống",
    }
}

pub async fn scan_hardware_devices() -> Vec<HardwareDeviceInfo> {
    let ps = r#"
$out = @()
Get-PnpDevice -PresentOnly -ErrorAction SilentlyContinue | ForEach-Object {
    $d = $_
    $prob = if ($d.Problem) { [int]$d.Problem } else { 0 }
    if ($d.Status -ne 'OK' -and $prob -eq 0) { $prob = 28 }
    if ($prob -eq 0 -and $d.Class -eq 'System') { return }
    $hw = ($d.HardwareID | Select-Object -First 1)
    $out += @{
        FriendlyName = if ($d.FriendlyName) { [string]$d.FriendlyName } else { [string]$d.InstanceId }
        ClassName = if ($d.Class) { [string]$d.Class } else { 'Unknown' }
        Status = [string]$d.Status
        ProblemCode = $prob
        HardwareId = if ($hw) { [string]$hw } else { '' }
        Manufacturer = if ($d.Manufacturer) { [string]$d.Manufacturer } else { '' }
    }
}
$out | ConvertTo-Json -Compress -Depth 3
"#;
    let res = process_runner::run_powershell(ps, |_| {}, Duration::from_secs(20)).await;
    let Ok(val) = serde_json::from_str::<serde_json::Value>(res.stdout.trim()) else {
        return Vec::new();
    };
    let arr: Vec<&serde_json::Value> = if let Some(a) = val.as_array() {
        a.iter().collect()
    } else if val.is_object() {
        vec![&val]
    } else {
        Vec::new()
    };

    let mut devices: Vec<HardwareDeviceInfo> = arr
        .into_iter()
        .map(|v| {
            let class_name = v["ClassName"].as_str().unwrap_or("Unknown").to_string();
            HardwareDeviceInfo {
                friendly_name: v["FriendlyName"].as_str().unwrap_or("Unknown Device").to_string(),
                group_name: map_device_group(&class_name).to_string(),
                class_name,
                status: v["Status"].as_str().unwrap_or("OK").to_string(),
                problem_code: v["ProblemCode"].as_i64().unwrap_or(0) as i32,
                hardware_id: v["HardwareId"].as_str().unwrap_or("").to_string(),
                manufacturer: v["Manufacturer"].as_str().unwrap_or("").to_string(),
                driver_version: String::new(),
            }
        })
        .collect();

    // Đưa thiết bị thiếu / lỗi lên đầu danh sách
    devices.sort_by(|a, b| {
        b.is_missing_or_error()
            .cmp(&a.is_missing_or_error())
            .then_with(|| a.friendly_name.cmp(&b.friendly_name))
    });
    devices
}

pub async fn install_whql_drivers_via_wu<F>(log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let ps = r#"
$ErrorActionPreference = 'Stop'
Write-Host "Dang tim kiem Driver WHQL chinh hang tu Windows Update..."
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$res = $searcher.Search("IsInstalled=0 and Type='Driver' and IsHidden=0")
if ($res.Updates.Count -eq 0) {
    Write-Host "He thong da co du Driver WHQL moi nhat!"
    exit 0
}
Write-Host "Tim thay $($res.Updates.Count) Driver WHQL. Dang tai ve..."
$toInstall = New-Object -ComObject Microsoft.Update.UpdateColl
foreach ($u in $res.Updates) { Write-Host "  + $($u.Title)"; $toInstall.Add($u) | Out-Null }
$dl = $session.CreateUpdateDownloader()
$dl.Updates = $toInstall
$dl.Download() | Out-Null
Write-Host "Dang cai dat Driver WHQL..."
$inst = $session.CreateUpdateInstaller()
$inst.Updates = $toInstall
$ir = $inst.Install()
Write-Host "Hoan tat! Ma ket qua: $($ir.ResultCode)"
"#;
    let r = process_runner::run_powershell(ps, log, Duration::from_secs(900)).await;
    (r.success(), if r.success() { "✓ Đã hoàn tất quét & cài đặt Driver WHQL từ Windows Update!".into() } else { format!("Lỗi Windows Update Driver: {}", r.stderr) })
}

pub async fn export_third_party_drivers<F>(dest_dir: &Path, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let _ = std::fs::create_dir_all(dest_dir);
    let arg = format!("/Destination:{}", dest_dir.display());
    let r = process_runner::run_process(
        "dism.exe",
        &["/Online", "/Export-Driver", &arg],
        log,
        Duration::from_secs(600),
    )
    .await;
    (r.success(), if r.success() { format!("✓ Đã sao lưu toàn bộ Driver ra thư mục:\n{}", dest_dir.display()) } else { format!("Lỗi DISM Export-Driver: {}", r.stderr) })
}

pub async fn install_drivers_from_inf_folder<F>(inf_dir: &Path, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    if !inf_dir.exists() {
        return (false, "Thư mục chứa Driver INF không tồn tại.".into());
    }
    let pattern = format!("{}\\*.inf", inf_dir.display());
    let r = process_runner::run_process(
        "pnputil.exe",
        &["/add-driver", &pattern, "/subdirs", "/install"],
        log,
        Duration::from_secs(600),
    )
    .await;
    let ok = r.exit_code == 0 || r.exit_code == 3010 || r.exit_code == 259;
    (ok, if ok { "✓ Đã nạp & cài đặt Driver INF thành công!".into() } else { format!("PnPUtil mã {}: {}", r.exit_code, r.stderr) })
}

pub async fn search_ms_update_catalog(query: &str) -> Vec<MsCatalogDriverItem> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let client = downloader::build_http_client();
    let encoded: String = url::form_urlencoded::byte_serialize(q.as_bytes()).collect();
    let search_url = format!("https://www.catalog.update.microsoft.com/Search.aspx?q={}", encoded);
    let Ok(resp) = client.get(&search_url).timeout(Duration::from_secs(20)).send().await else {
        return Vec::new();
    };
    let Ok(html) = resp.text().await else {
        return Vec::new();
    };

    let row_re = Regex::new(r#"(?s)<tr[^>]+id="([0-9a-fA-F\-]{36})_R\d+"[^>]*>(.*?)</tr>"#).unwrap();
    let td_re = Regex::new(r"(?s)<td[^>]*>(.*?)</td>").unwrap();
    let tag_re = Regex::new(r"<[^>]+>").unwrap();

    let mut out = Vec::new();
    for cap in row_re.captures_iter(&html).take(25) {
        let uid = cap[1].to_string();
        let cols: Vec<String> = td_re
            .captures_iter(&cap[2])
            .map(|c| {
                tag_re
                    .replace_all(&c[1], " ")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        if cols.len() >= 6 {
            out.push(MsCatalogDriverItem {
                update_id: uid,
                title: cols[1].clone(),
                products: cols[2].clone(),
                classification: cols[3].clone(),
                last_updated: cols[4].clone(),
                size: cols[5].clone(),
                search_page_url: search_url.clone(),
            });
        }
    }
    out
}
