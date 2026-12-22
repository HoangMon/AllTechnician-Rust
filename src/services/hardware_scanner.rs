//! Quét phần cứng siêu tốc bằng Win32 API trực tiếp + bổ sung TPM 2.0 & PartitionStyle (GPT/MBR).

use std::time::Duration;

use crate::models::{DrivePartitionInfo, HardwareInfo};
use crate::services::{process_runner, win32_native};

/// Quét tức thì (< 5ms) bằng Win32 API thuần (không gọi PowerShell) để giao diện hiển thị ngay lập tức
/// trên Frame đầu tiên — đặc biệt quan trọng cho máy ảo (VM) và máy chip ARM64.
pub fn scan_hardware_instant() -> HardwareInfo {
    let firmware_type = win32_native::detect_firmware_type();
    let ram = win32_native::get_ram_snapshot();
    let cpu_name = win32_native::read_hklm_string(
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    )
    .filter(|s| !s.is_empty())
    .unwrap_or_else(|| {
        std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "Unknown CPU".to_string())
    });

    let is_admin = win32_native::is_current_process_admin();
    let (os_name, os_build) = read_os_version();
    let (is_secure_boot, secure_boot_status) = read_secure_boot(&firmware_type);

    let sys_drive = std::env::var("SystemDrive")
        .unwrap_or_else(|_| "C:".to_string())
        .to_ascii_uppercase();

    let default_style = if firmware_type == "UEFI" { "GPT" } else { "MBR" };
    let drives: Vec<DrivePartitionInfo> = win32_native::list_fixed_drives()
        .into_iter()
        .map(|(letter, label, fs, total_gb, free_gb)| {
            let disk_num = win32_native::try_get_disk_and_partition_number(&letter)
                .map(|(d, _)| d)
                .unwrap_or(-1);
            DrivePartitionInfo {
                is_system_drive: letter.eq_ignore_ascii_case(&sys_drive),
                drive_letter: letter,
                volume_label: label,
                file_system: fs,
                total_size_gb: total_gb,
                free_space_gb: free_gb,
                disk_number: disk_num,
                partition_style: default_style.to_string(),
            }
        })
        .collect();

    let mut staging_drive = sys_drive.clone();
    let mut non_sys_ntfs: Vec<&DrivePartitionInfo> = drives
        .iter()
        .filter(|d| !d.is_system_drive && d.file_system.eq_ignore_ascii_case("NTFS"))
        .collect();
    non_sys_ntfs.sort_by(|a, b| {
        b.free_space_gb
            .partial_cmp(&a.free_space_gb)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    if let Some(best) = non_sys_ntfs.first() {
        staging_drive = best.drive_letter.clone();
    } else if let Some(any_other) = drives.iter().find(|d| !d.is_system_drive) {
        staging_drive = any_other.drive_letter.clone();
    }

    HardwareInfo {
        firmware_type,
        partition_style: default_style.to_string(),
        total_ram_gb: ram.total_gb,
        tpm_info: "Đang kiểm tra...".to_string(),
        has_tpm20: false,
        tpm_detected: false,
        secure_boot_status,
        is_secure_boot_enabled: is_secure_boot,
        cpu_name,
        os_name,
        os_build,
        system_drive: sys_drive,
        staging_drive,
        is_administrator: is_admin,
        bitlocker_encrypted_count: 0,
        bitlocker_checked: false,
        storage_driver_status: "Đang quét...".to_string(),
        storage_driver_ok: true,
        drives,
    }
}

pub async fn scan_hardware() -> HardwareInfo {
    let mut info = scan_hardware_instant();
    let mut drives = std::mem::take(&mut info.drives);

    // Enrich TPM 2.0 & true Disk PartitionStyle via fast 5-second PowerShell query
    enrich_tpm_and_disk_style(&mut info, &mut drives).await;

    if let Some(sys_drv) = drives.iter().find(|d| d.is_system_drive) {
        info.partition_style = sys_drv.partition_style.clone();
    }

    info.drives = drives;
    info
}

fn read_os_version() -> (String, String) {
    let mut name = win32_native::read_hklm_string(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "ProductName",
    )
    .unwrap_or_else(|| "Windows".to_string());
    let build = win32_native::read_hklm_string(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuild",
    )
    .unwrap_or_default();

    if let Ok(bnum) = build.trim().parse::<u32>() {
        if bnum >= 22000 && name.contains("Windows 10") {
            name = name.replace("Windows 10", "Windows 11");
        }
    }
    if !name.starts_with("Microsoft ") {
        name = format!("Microsoft {}", name);
    }
    (name, build)
}

fn read_secure_boot(firmware: &str) -> (bool, String) {
    if firmware != "UEFI" {
        return (false, "Không hỗ trợ (Legacy BIOS)".to_string());
    }
    match win32_native::read_hklm_dword(
        r"SYSTEM\CurrentControlSet\Control\SecureBoot\State",
        "UEFISecureBootEnabled",
    ) {
        Some(1) => (true, "Đang bật (Enabled)".to_string()),
        Some(_) => (false, "Đang tắt (Disabled)".to_string()),
        None => (false, "Không hỗ trợ / Chưa bật".to_string()),
    }
}

async fn enrich_tpm_and_disk_style(info: &mut HardwareInfo, drives: &mut [DrivePartitionInfo]) {
    let ps = r#"
$res = @{
    TpmDetected = $false; HasTpm20 = $false; TpmText = 'Không có TPM 2.0';
    BitLockerCount = 0; BitLockerChecked = $false;
    StorageDriver = 'Chuẩn Windows'; StorageDriverOk = $true;
    Parts = @()
}
try {
    $tpm = Get-CimInstance -Namespace 'root\cimv2\security\microsofttpm' -ClassName 'Win32_Tpm' -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($tpm) {
        $res.TpmDetected = $true
        $spec = [string]$tpm.SpecVersion
        if ($spec -match '2\.0') {
            $res.HasTpm20 = $true
            $res.TpmText = 'TPM 2.0 (Đạt chuẩn Win 11)'
        } else {
            $res.TpmText = "TPM $spec (Cũ — cần Bypass Win 11)"
        }
    } else {
        $pnp = Get-CimInstance -ClassName Win32_PnPEntity -Filter "Name LIKE '%Trusted Platform Module%'" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($pnp) {
            $res.TpmDetected = $true
            if ($pnp.Name -match '2\.0') {
                $res.HasTpm20 = $true
                $res.TpmText = 'TPM 2.0 (Đạt chuẩn Win 11)'
            } else {
                $res.TpmText = [string]$pnp.Name
            }
        }
    }
} catch {}
try {
    $blVols = Get-BitLockerVolume -ErrorAction SilentlyContinue
    if ($blVols) {
        $res.BitLockerChecked = $true
        $enc = @($blVols | Where-Object { $_.ProtectionStatus -eq 'On' -or $_.VolumeStatus -match 'Encrypted|InProgress' })
        $res.BitLockerCount = $enc.Count
    } else {
        $bde = (manage-bde.exe -status 2>$null) -join "`n"
        if ($bde) {
            $res.BitLockerChecked = $true
            $res.BitLockerCount = ([regex]::Matches($bde, 'Protection Status:\s*Protection On')).Count
        }
    }
} catch {}
try {
    $ctrls = Get-PnpDevice -Class 'SCSIAdapter','HDC' -PresentOnly -ErrorAction SilentlyContinue
    if ($ctrls) {
        $bad = @($ctrls | Where-Object { $_.Status -ne 'OK' })
        if ($bad.Count -gt 0) {
            $res.StorageDriverOk = $false
            $res.StorageDriver = "Lỗi ($($bad.Count))"
        } else {
            $names = ($ctrls | ForEach-Object { [string]$_.FriendlyName }) -join ' '
            if ($names -match 'VMD|RST|Rapid Storage') { $res.StorageDriver = 'Intel RST/VMD' }
            elseif ($names -match 'NVMe|NVM Express') { $res.StorageDriver = 'NVMe' }
            elseif ($names -match 'RAID') { $res.StorageDriver = 'RAID' }
            elseif ($names -match 'AHCI|SATA') { $res.StorageDriver = 'SATA/AHCI' }
            else { $res.StorageDriver = 'OK' }
        }
    }
} catch {}
try {
    $disks = @{}
    Get-Disk -ErrorAction SilentlyContinue | ForEach-Object { $disks[$_.Number] = [string]$_.PartitionStyle }
    $parts = @()
    Get-Partition -ErrorAction SilentlyContinue | Where-Object { $_.DriveLetter } | ForEach-Object {
        $st = if ($disks.ContainsKey($_.DiskNumber)) { $disks[$_.DiskNumber] } else { 'GPT' }
        $parts += @{ Letter = "$($_.DriveLetter):"; Disk = $_.DiskNumber; Style = $st }
    }
    $res.Parts = $parts
} catch {}
$res | ConvertTo-Json -Compress -Depth 4
"#;

    let res = process_runner::run_powershell(ps, |_| {}, Duration::from_secs(5)).await;
    if res.exit_code == -2 {
        info.tpm_info = "Không có TPM 2.0 (WMI chậm/không hỗ trợ)".to_string();
        info.storage_driver_status = "Chưa rõ".to_string();
        return;
    }
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(res.stdout.trim()) {
        info.tpm_detected = val["TpmDetected"].as_bool().unwrap_or(false);
        info.has_tpm20 = val["HasTpm20"].as_bool().unwrap_or(false);
        if let Some(txt) = val["TpmText"].as_str() {
            info.tpm_info = txt.to_string();
        }
        info.bitlocker_checked = val["BitLockerChecked"].as_bool().unwrap_or(false);
        info.bitlocker_encrypted_count = val["BitLockerCount"].as_u64().unwrap_or(0) as usize;
        info.storage_driver_ok = val["StorageDriverOk"].as_bool().unwrap_or(true);
        if let Some(sd) = val["StorageDriver"].as_str() {
            info.storage_driver_status = sd.to_string();
        }
        if let Some(arr) = val["Parts"].as_array() {
            for p in arr {
                let letter = p["Letter"].as_str().unwrap_or("");
                let disk = p["Disk"].as_i64().unwrap_or(-1) as i32;
                let style = p["Style"].as_str().unwrap_or("");
                if let Some(d) = drives
                    .iter_mut()
                    .find(|d| d.drive_letter.eq_ignore_ascii_case(letter))
                {
                    if disk >= 0 {
                        d.disk_number = disk;
                    }
                    if !style.is_empty() {
                        d.partition_style = style.to_string();
                    }
                }
            }
        }
    } else {
        info.tpm_info = "Không xác định TPM".to_string();
        info.storage_driver_status = "Chưa rõ".to_string();
    }
}
