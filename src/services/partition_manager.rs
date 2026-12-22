//! Quản lý phân vùng ổ cứng trực tuyến (Chia ổ, Gộp vùng trống, Xóa phân vùng an toàn, Tắt Hibernation).

use std::time::Duration;

use regex::Regex;

use crate::models::VolumePartitionInfo;
use crate::services::{process_runner, win32_native};

pub async fn get_volume_partitions() -> Vec<VolumePartitionInfo> {
    let sys_drive = std::env::var("SystemDrive")
        .unwrap_or_else(|_| "C:".to_string())
        .to_ascii_uppercase();

    let ps = r#"
$out = @()
Get-Partition -ErrorAction SilentlyContinue | Where-Object { $_.DriveLetter } | Sort-Object DriveLetter | ForEach-Object {
    $p = $_
    $dl = [string]$p.DriveLetter
    $vol = Get-Volume -DriveLetter $dl -ErrorAction SilentlyContinue
    $supp = Get-PartitionSupportedSize -DiskNumber $p.DiskNumber -PartitionNumber $p.PartitionNumber -ErrorAction SilentlyContinue
    $maxShrink = 0; $maxExt = 0
    if ($supp) {
        $maxShrink = [Math]::Max(0, [Math]::Round(($p.Size - $supp.SizeMin) / 1GB, 2))
        $maxExt = [Math]::Max(0, [Math]::Round(($supp.SizeMax - $p.Size) / 1GB, 2))
    }
    $out += @{
        DriveLetter = "${dl}:"
        Label = if ($vol -and $vol.FileSystemLabel) { [string]$vol.FileSystemLabel } else { '' }
        FileSystem = if ($vol -and $vol.FileSystem) { [string]$vol.FileSystem } else { 'NTFS' }
        TotalGb = if ($vol) { [Math]::Round($vol.Size / 1GB, 2) } else { [Math]::Round($p.Size / 1GB, 2) }
        FreeGb = if ($vol) { [Math]::Round($vol.SizeRemaining / 1GB, 2) } else { 0 }
        DiskNumber = [int]$p.DiskNumber
        PartitionNumber = [int]$p.PartitionNumber
        MaxShrinkableGb = $maxShrink
        MaxExtendableGb = $maxExt
    }
}
$out | ConvertTo-Json -Compress -Depth 3
"#;

    let res = process_runner::run_powershell(ps, |_| {}, Duration::from_secs(20)).await;
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(res.stdout.trim()) {
        let items: Vec<&serde_json::Value> = if let Some(arr) = val.as_array() {
            arr.iter().collect()
        } else if val.is_object() {
            vec![&val]
        } else {
            Vec::new()
        };

        let mut list = Vec::new();
        for item in items {
            let dl = item["DriveLetter"].as_str().unwrap_or("").to_string();
            if dl.is_empty() {
                continue;
            }
            list.push(VolumePartitionInfo {
                is_system: dl.eq_ignore_ascii_case(&sys_drive),
                drive_letter: dl,
                label: item["Label"].as_str().unwrap_or("").to_string(),
                file_system: item["FileSystem"].as_str().unwrap_or("NTFS").to_string(),
                total_gb: item["TotalGb"].as_f64().unwrap_or(0.0),
                free_gb: item["FreeGb"].as_f64().unwrap_or(0.0),
                disk_number: item["DiskNumber"].as_i64().unwrap_or(-1) as i32,
                partition_number: item["PartitionNumber"].as_i64().unwrap_or(-1) as i32,
                max_shrinkable_gb: item["MaxShrinkableGb"].as_f64().unwrap_or(0.0),
                max_extendable_gb: item["MaxExtendableGb"].as_f64().unwrap_or(0.0),
            });
        }
        if !list.is_empty() {
            return list;
        }
    }

    // Fallback siêu nhanh qua Win32 API nếu PowerShell Storage bị lỗi
    win32_native::list_fixed_drives()
        .into_iter()
        .map(|(letter, label, fs, total_gb, free_gb)| {
            let (disk, part) = win32_native::try_get_disk_and_partition_number(&letter).unwrap_or((-1, -1));
            VolumePartitionInfo {
                is_system: letter.eq_ignore_ascii_case(&sys_drive),
                drive_letter: letter,
                label,
                file_system: fs,
                total_gb,
                free_gb,
                disk_number: disk,
                partition_number: part,
                max_shrinkable_gb: 0.0,
                max_extendable_gb: 0.0,
            }
        })
        .collect()
}

/// Tách phân vùng mới từ một phân vùng hiện có (khóa an toàn tối thiểu 35 GB cho ổ C:).
pub async fn split_partition<F>(
    drive_letter: &str,
    split_gb: i32,
    new_label: &str,
    log: F,
) -> (bool, String, String)
where
    F: FnMut(String) + Send,
{
    if split_gb < 5 {
        return (false, String::new(), "Dung lượng tách tối thiểu là 5 GB.".into());
    }
    let ch = drive_letter
        .trim()
        .chars()
        .next()
        .unwrap_or('C')
        .to_ascii_uppercase();
    let clean_label: String = new_label
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-'))
        .take(24)
        .collect();
    let label = if clean_label.trim().is_empty() {
        "Data".to_string()
    } else {
        clean_label.trim().to_string()
    };

    let ps = format!(
        r#"
$ErrorActionPreference = 'Stop'
$src = '{ch}'
$splitBytes = [int64]{split_gb} * 1GB
$part = Get-Partition -DriveLetter $src
$supp = Get-PartitionSupportedSize -DiskNumber $part.DiskNumber -PartitionNumber $part.PartitionNumber
$newSize = $part.Size - $splitBytes
if ($newSize -lt $supp.SizeMin) {{
    throw "Khong du dung luong cat tach! Toi da cat duoc $([Math]::Floor(($part.Size - $supp.SizeMin)/1GB)) GB."
}}
if ($src -eq 'C' -and $newSize -lt (35 * 1GB)) {{
    throw "Bao ve an toan: Khong cho phep thu nho o C: xuong duoi 35 GB!"
}}
Write-Host "Dang thu nho o ${{src}}: di {split_gb} GB..."
Resize-Partition -DriveLetter $src -Size $newSize
Start-Sleep -Seconds 1
$used = @([System.IO.DriveInfo]::GetDrives() | ForEach-Object {{ $_.Name.Substring(0,1).ToUpper() }})
$pref = $null
foreach ($c in [char[]]([int][char]'D'..[int][char]'Z')) {{
    if ($used -notcontains [string]$c) {{ $pref = [string]$c; break }}
}}
$newPart = New-Partition -DiskNumber $part.DiskNumber -UseMaximumSize
Format-Volume -Partition $newPart -FileSystem NTFS -NewFileSystemLabel '{label}' -Confirm:$false | Out-Null
if ($pref) {{
    Add-PartitionAccessPath -DiskNumber $newPart.DiskNumber -PartitionNumber $newPart.PartitionNumber -AccessPath "${{pref}}:\"
    Write-Host "CREATED_DRIVE=${{pref}}:"
}} else {{
    Add-PartitionAccessPath -DiskNumber $newPart.DiskNumber -PartitionNumber $newPart.PartitionNumber -AssignDriveLetter
    $ref = Get-Partition -DiskNumber $newPart.DiskNumber -PartitionNumber $newPart.PartitionNumber
    Write-Host "CREATED_DRIVE=$($ref.DriveLetter):"
}}
"#
    );

    let res = process_runner::run_powershell(&ps, log, Duration::from_secs(120)).await;
    let re = Regex::new(r"CREATED_DRIVE=([A-Z]:)").unwrap();
    let created = re
        .captures(&res.stdout)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    if res.success() && !created.is_empty() {
        (true, created.clone(), format!("✓ Đã tách thành công ổ mới {} ({} GB · {})!", created, split_gb, label))
    } else {
        (false, created, format!("Lỗi tách phân vùng: {}", res.stderr))
    }
}

pub async fn extend_partition<F>(drive_letter: &str, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let ch = drive_letter.trim().chars().next().unwrap_or('C').to_ascii_uppercase();
    let ps = format!(
        r#"
$ErrorActionPreference = 'Stop'
$p = Get-Partition -DriveLetter '{ch}'
$supp = Get-PartitionSupportedSize -DiskNumber $p.DiskNumber -PartitionNumber $p.PartitionNumber
if ($supp.SizeMax -le $p.Size) {{ throw "Khong co vung trong (Unallocated) lien ke ben phai de gop." }}
Resize-Partition -DriveLetter '{ch}' -Size $supp.SizeMax
Write-Host "Da mo rong o {ch}: thanh cong!"
"#
    );
    let res = process_runner::run_powershell(&ps, log, Duration::from_secs(60)).await;
    if res.success() {
        (true, format!("✓ Đã mở rộng ổ {}: gộp hết vùng trống liền kề!", ch))
    } else {
        (false, format!("Không thể mở rộng ổ {}: {}", ch, res.stderr))
    }
}

pub async fn delete_partition<F>(drive_letter: &str, auto_merge_prev: bool, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let ch = drive_letter.trim().chars().next().unwrap_or('D').to_ascii_uppercase();
    let sys_ch = std::env::var("SystemDrive")
        .unwrap_or_else(|_| "C:".to_string())
        .chars()
        .next()
        .unwrap_or('C')
        .to_ascii_uppercase();
    if ch == sys_ch {
        return (false, "Khóa an toàn: Không thể xóa phân vùng chứa Windows!".into());
    }

    let ps = format!(
        r#"
$ErrorActionPreference = 'Stop'
$ch = '{ch}'
$part = Get-Partition -DriveLetter $ch
if ($part.IsSystem -or $part.IsBoot -or (Test-Path "${{ch}}:\Windows\System32\ntoskrnl.exe")) {{
    throw "Bao ve an toan: Day la phan vung he thong / khoi dong!"
}}
$prev = Get-Partition -DiskNumber $part.DiskNumber | Where-Object {{ $_.Offset -lt $part.Offset -and $_.DriveLetter }} | Sort-Object Offset -Descending | Select-Object -First 1
Remove-Partition -DriveLetter $ch -Confirm:$false
if (${auto_merge} -and $prev) {{
    Start-Sleep -Seconds 1
    $prevNow = Get-Partition -DriveLetter $prev.DriveLetter
    $supp = Get-PartitionSupportedSize -DiskNumber $prevNow.DiskNumber -PartitionNumber $prevNow.PartitionNumber
    if ($supp.SizeMax -gt $prevNow.Size) {{
        Resize-Partition -DriveLetter $prevNow.DriveLetter -Size $supp.SizeMax
        Write-Host "MERGED_TO=$($prevNow.DriveLetter):"
    }}
}}
Write-Host "Da xoa phan vung ${{ch}}: thanh cong!"
"#,
        auto_merge = if auto_merge_prev { "true" } else { "false" }
    );
    let res = process_runner::run_powershell(&ps, log, Duration::from_secs(60)).await;
    if res.success() {
        (true, format!("✓ Đã xóa phân vùng {}: an toàn!", ch))
    } else {
        (false, format!("Lỗi xóa phân vùng {}: {}", ch, res.stderr))
    }
}

pub async fn disable_hibernation<F>(log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let res = process_runner::run_process("powercfg.exe", &["-h", "off"], log, Duration::from_secs(20)).await;
    if res.success() {
        (true, "✓ Đã tắt Hibernation (xóa hiberfil.sys) để tăng dung lượng trống cắt tách ổ!".into())
    } else {
        (false, format!("Không tắt được Hibernation: {}", res.stderr))
    }
}
