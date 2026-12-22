//! Sức Khỏe Phần Cứng & Tối Ưu Tức Thì:
//! - Giải phóng RAM trực tiếp qua Win32 (`EmptyWorkingSet` + `NtSetSystemInformation` Standby Purge).
//! - Kiểm tra sức khỏe ổ cứng S.M.A.R.T & chạy CHKDSK `/scan` online.
//! - Quét thông số thanh RAM vật lý (`Win32_PhysicalMemory`) & Test lỗi RAM 4-pattern (`0x55/0xAA/0xFF/0x00`) thuần Rust không qua GC.
//! - Dọn rác thông minh 7 danh mục + lịch dọn tự động hàng tuần + khởi động thẳng vào BIOS UEFI.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use walkdir::WalkDir;

use crate::models::{DiskHealthInfo, RamModuleInfo, SmartCleanupCategory};
use crate::services::{process_runner, win32_native};

pub async fn get_disk_smart_health() -> Vec<DiskHealthInfo> {
    let ps = r#"
$alerts = @{}
Get-CimInstance -Namespace root\wmi -ClassName MSStorageDriver_FailurePredictStatus -ErrorAction SilentlyContinue | ForEach-Object {
    if ($_.PredictFailure) { $alerts[$_.InstanceName] = $true }
}
$out = @()
Get-PhysicalDisk -ErrorAction SilentlyContinue | Sort-Object DeviceId | ForEach-Object {
    $d = $_
    $rel = $d | Get-StorageReliabilityCounter -ErrorAction SilentlyContinue
    $out += @{
        DeviceId = [string]$d.DeviceId
        FriendlyName = [string]$d.FriendlyName
        MediaType = [string]$d.MediaType
        BusType = [string]$d.BusType
        SizeGb = [Math]::Round($d.Size / 1GB, 1)
        HealthStatus = [string]$d.HealthStatus
        OperationalStatus = [string]$d.OperationalStatus
        TemperatureC = if ($rel) { $rel.Temperature } else { $null }
        WearPercent = if ($rel) { $rel.Wear } else { $null }
        ReadErrors = if ($rel) { [int64]$rel.ReadErrorsUncorrected } else { 0 }
        WriteErrors = if ($rel) { [int64]$rel.WriteErrorsUncorrected } else { 0 }
        PowerOnHours = if ($rel) { $rel.PowerOnHours } else { $null }
        PredictFailure = ($alerts.Count -gt 0 -and $d.HealthStatus -ne 'Healthy')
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

    arr.into_iter()
        .map(|v| DiskHealthInfo {
            device_id: v["DeviceId"].as_str().unwrap_or("").to_string(),
            friendly_name: v["FriendlyName"].as_str().unwrap_or("Ổ cứng").to_string(),
            media_type: v["MediaType"].as_str().unwrap_or("SSD").to_string(),
            bus_type: v["BusType"].as_str().unwrap_or("SATA").to_string(),
            size_gb: v["SizeGb"].as_f64().unwrap_or(0.0),
            health_status: v["HealthStatus"].as_str().unwrap_or("Healthy").to_string(),
            operational_status: v["OperationalStatus"].as_str().unwrap_or("OK").to_string(),
            temperature_c: v["TemperatureC"].as_i64().map(|x| x as i32),
            wear_percent: v["WearPercent"].as_i64().map(|x| x as i32),
            read_errors_uncorrected: v["ReadErrors"].as_i64().unwrap_or(0),
            write_errors_uncorrected: v["WriteErrors"].as_i64().unwrap_or(0),
            power_on_hours: v["PowerOnHours"].as_i64(),
            predict_failure: v["PredictFailure"].as_bool().unwrap_or(false),
        })
        .collect()
}

pub async fn run_online_chkdsk<F>(drive_letter: &str, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let r = process_runner::run_process("chkdsk.exe", &[drive_letter, "/scan"], log, Duration::from_secs(600)).await;
    let ok = r.success() && !r.stdout.to_ascii_lowercase().contains("found problems");
    (ok, if ok { format!("✓ Ổ {} sạch lỗi hệ thống tệp (CHKDSK /scan OK)!", drive_letter) } else { format!("⚠ CHKDSK phát hiện vấn đề trên ổ {} (xem nhật ký).", drive_letter) })
}

pub async fn get_ram_modules() -> Vec<RamModuleInfo> {
    let ps = r#"
$out = @()
Get-CimInstance Win32_PhysicalMemory -ErrorAction SilentlyContinue | ForEach-Object {
    $t = switch ([int]$_.SMBIOSMemoryType) {
        20 { 'DDR' } 21 { 'DDR2' } 24 { 'DDR3' } 26 { 'DDR4' } 34 { 'DDR5' } default { 'DDR' }
    }
    $spd = if ($_.ConfiguredClockSpeed) { [int]$_.ConfiguredClockSpeed } else { [int]$_.Speed }
    $out += @{
        DeviceLocator = [string]$_.DeviceLocator
        Manufacturer = [string]$_.Manufacturer
        PartNumber = ([string]$_.PartNumber).Trim()
        CapacityGb = [Math]::Round($_.Capacity / 1GB, 1)
        SpeedMhz = $spd
        MemoryType = $t
    }
}
$out | ConvertTo-Json -Compress -Depth 3
"#;
    let res = process_runner::run_powershell(ps, |_| {}, Duration::from_secs(15)).await;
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

    arr.into_iter()
        .map(|v| RamModuleInfo {
            device_locator: v["DeviceLocator"].as_str().unwrap_or("DIMM").to_string(),
            manufacturer: v["Manufacturer"].as_str().unwrap_or("Unknown").to_string(),
            part_number: v["PartNumber"].as_str().unwrap_or("").to_string(),
            capacity_gb: v["CapacityGb"].as_f64().unwrap_or(0.0),
            speed_mhz: v["SpeedMhz"].as_i64().unwrap_or(0) as i32,
            memory_type: v["MemoryType"].as_str().unwrap_or("DDR4").to_string(),
        })
        .collect()
}

/// Test RAM 4-pattern (`0x55`, `0xAA`, `0xFF`, `0x00`) theo từng khối 32 MB hoàn toàn bằng bộ nhớ Rust native.
pub fn run_quick_ram_test_sync<F>(requested_mb: i32, mut on_log: F) -> (bool, String)
where
    F: FnMut(String),
{
    let snap = win32_native::get_ram_snapshot();
    let max_mb = ((snap.available_gb * 1024.0 * 0.45) as i32).clamp(128, 2048);
    let test_mb = requested_mb.clamp(128, max_mb);
    let block_count = (test_mb / 32).max(1) as usize;
    let block_len = 32 * 1024 * 1024usize;

    on_log(format!(
        "→ Bắt đầu cấp phát {} MB ({} khối × 32 MB) kiểm tra 4 mẫu bit (0x55, 0xAA, 0xFF, 0x00)...",
        block_count * 32,
        block_count
    ));

    let mut blocks: Vec<Vec<u8>> = Vec::with_capacity(block_count);
    for _ in 0..block_count {
        blocks.push(vec![0u8; block_len]);
    }

    let patterns: [u8; 4] = [0x55, 0xAA, 0xFF, 0x00];
    let mut errors: usize = 0;

    for (p_idx, &pat) in patterns.iter().enumerate() {
        on_log(format!("  [Pass {}/4] Ghi & đối chiếu mẫu bit 0x{:02X}...", p_idx + 1, pat));
        for (b_idx, block) in blocks.iter_mut().enumerate() {
            block.fill(pat);
            for (off, &val) in block.iter().enumerate() {
                if val != pat {
                    errors += 1;
                    if errors <= 5 {
                        on_log(format!(
                            "  ❌ Lỗi bit tại khối #{} offset 0x{:X}: kỳ vọng 0x{:02X}, đọc 0x{:02X}",
                            b_idx, off, pat, val
                        ));
                    }
                }
            }
        }
    }

    if errors == 0 {
        (true, format!("✓ TEST RAM ĐẠT 100%! Đã kiểm tra {} MB qua 4 vòng bit-pattern — 0 lỗi.", block_count * 32))
    } else {
        (false, format!("❌ PHÁT HIỆN {} LỖI BIT RAM! Nên vệ sinh chân RAM hoặc thay thanh RAM lỗi.", errors))
    }
}

fn cleanup_paths_for_key(key: &str) -> Vec<PathBuf> {
    let win = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
    let local = dirs::data_local_dir().unwrap_or_default();
    match key {
        "temp" => vec![std::env::temp_dir(), win.join("Temp")],
        "wu_cache" => vec![win.join(r"SoftwareDistribution\Download")],
        "browser_cache" => vec![
            local.join(r"Google\Chrome\User Data\Default\Cache\Cache_Data"),
            local.join(r"Google\Chrome\User Data\Default\Code Cache"),
            local.join(r"Microsoft\Edge\User Data\Default\Cache\Cache_Data"),
            local.join(r"Microsoft\Edge\User Data\Default\Code Cache"),
            local.join(r"CocCoc\Browser\User Data\Default\Cache\Cache_Data"),
            local.join(r"BraveSoftware\Brave-Browser\User Data\Default\Cache\Cache_Data"),
        ],
        "prefetch_wer" => vec![
            win.join("Prefetch"),
            win.join("Minidump"),
            PathBuf::from(r"C:\ProgramData\Microsoft\Windows\WER\ReportQueue"),
            PathBuf::from(r"C:\ProgramData\Microsoft\Windows\WER\ReportArchive"),
        ],
        "delivery_opt" => vec![win.join(r"SoftwareDistribution\DeliveryOptimization")],
        "dx_cache" => vec![
            local.join("D3DSCache"),
            local.join(r"NVIDIA\DXCache"),
            local.join(r"AMD\DxCache"),
        ],
        _ => Vec::new(),
    }
}

pub fn scan_smart_cleanup_sync() -> Vec<SmartCleanupCategory> {
    let defs = [
        ("temp", "🗂 File tạm Windows & User Temp", "File rác sinh ra trong quá trình cài đặt & sử dụng ứng dụng"),
        ("wu_cache", "🔄 Bộ đệm tải Windows Update cũ", "Gói cập nhật cũ nằm trong SoftwareDistribution\\Download"),
        ("browser_cache", "🌐 Cache trình duyệt (Chrome / Edge / Cốc Cốc)", "Bộ đệm ảnh/JS cũ (không xóa mật khẩu hay lịch sử đăng nhập)"),
        ("prefetch_wer", "📋 Prefetch, Crash Dump & Nhật ký lỗi WER", "Bản ghi sự cố màn hình xanh và bộ đệm khởi chạy cũ"),
        ("delivery_opt", "📦 Cache Delivery Optimization (P2P Update)", "Bộ nhớ chia sẻ gói cập nhật ngang hàng"),
        ("dx_cache", "🎮 DirectX Shader & Thumbnail Cache", "Bộ đệm đổ bóng GPU DirectX/NVIDIA/AMD"),
        ("recycle_bin", "🗑 Thùng rác Windows (Recycle Bin)", "Dọn sạch toàn bộ tệp đã xóa nằm trong Thùng rác"),
    ];

    defs.into_iter()
        .map(|(key, title, desc)| {
            let mut size_bytes = 0u64;
            let mut file_count = 0usize;
            for dir in cleanup_paths_for_key(key) {
                if !dir.exists() {
                    continue;
                }
                for entry in WalkDir::new(&dir).into_iter().filter_map(|e| e.ok()) {
                    if entry.file_type().is_file() {
                        if let Ok(m) = entry.metadata() {
                            size_bytes += m.len();
                            file_count += 1;
                        }
                    }
                }
            }
            SmartCleanupCategory {
                key: key.to_string(),
                title: title.to_string(),
                description: desc.to_string(),
                is_selected: true,
                size_bytes,
                file_count,
            }
        })
        .collect()
}

pub fn execute_smart_cleanup_sync<F>(categories: &[SmartCleanupCategory], mut log: F) -> (u64, usize)
where
    F: FnMut(String),
{
    let mut freed_bytes = 0u64;
    let mut deleted_files = 0usize;

    for cat in categories.iter().filter(|c| c.is_selected) {
        if cat.key == "recycle_bin" {
            log("→ Đang làm trống Thùng rác Windows (SHEmptyRecycleBinW)...".into());
            win32_native::empty_recycle_bin_silent();
            continue;
        }
        log(format!("→ Đang dọn: {}...", cat.title));
        for dir in cleanup_paths_for_key(&cat.key) {
            if !dir.exists() {
                continue;
            }
            for entry in WalkDir::new(&dir).contents_first(true).into_iter().filter_map(|e| e.ok()) {
                let p = entry.path();
                if p == dir {
                    continue;
                }
                if entry.file_type().is_file() {
                    let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    if fs::remove_file(p).is_ok() {
                        freed_bytes += len;
                        deleted_files += 1;
                    }
                } else if entry.file_type().is_dir() {
                    let _ = fs::remove_dir(p);
                }
            }
        }
    }
    (freed_bytes, deleted_files)
}

pub async fn set_weekly_auto_cleanup<F>(enable: bool, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    if enable {
        let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
foreach ($p in @($env:TEMP,'C:\Windows\Temp','C:\Windows\Prefetch','C:\ProgramData\Microsoft\Windows\WER\ReportQueue')) {
    if (Test-Path $p) { Get-ChildItem -LiteralPath $p -Force | Remove-Item -Recurse -Force }
}
"#;
        let _ = fs::write(r"C:\ProgramData\AllTech_SmartClean.ps1", script.as_bytes());
        let ps = r#"
$action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "C:\ProgramData\AllTech_SmartClean.ps1"'
$trigger = New-ScheduledTaskTrigger -Weekly -DaysOfWeek Sunday -At 12:00PM
$settings = New-ScheduledTaskSettingsSet -StartWhenAvailable -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
$principal = New-ScheduledTaskPrincipal -UserId 'SYSTEM' -RunLevel Highest
Register-ScheduledTask -TaskName 'AllTech_AutoSmartCleanup' -Action $action -Trigger $trigger -Settings $settings -Principal $principal -Force | Out-Null
Write-Host 'Da bat lich tu dong don rac hang tuan (Chu Nhat 12:00)!'
"#;
        let r = process_runner::run_powershell(ps, log, Duration::from_secs(30)).await;
        (r.success(), "✓ Đã bật lịch tự động dọn rác Chủ Nhật 12:00 hàng tuần!".into())
    } else {
        let ps = r#"
Unregister-ScheduledTask -TaskName 'AllTech_AutoSmartCleanup' -Confirm:$false -ErrorAction SilentlyContinue
Remove-Item 'C:\ProgramData\AllTech_SmartClean.ps1' -Force -ErrorAction SilentlyContinue
Write-Host 'Da tat lich tu dong don rac!'
"#;
        let r = process_runner::run_powershell(ps, log, Duration::from_secs(20)).await;
        (r.success(), "✓ Đã tắt lịch tự động dọn rác hàng tuần!".into())
    }
}

pub async fn reboot_to_uefi_firmware<F>(log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let r = process_runner::run_process(
        "shutdown.exe",
        &["/r", "/fw", "/t", "3", "/c", "AllTechnician: Dang khoi dong thang vao BIOS UEFI..."],
        log,
        Duration::from_secs(10),
    )
    .await;
    (r.success(), if r.success() { "✓ Máy sẽ khởi động thẳng vào BIOS UEFI sau 3 giây!".into() } else { format!("Không vào được UEFI (máy có thể đang chạy Legacy BIOS): {}", r.stderr) })
}
