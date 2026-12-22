//! Tạo USB Boot Windows (1 phân vùng GPT/FAT32 tự cắt WIM >4GB hoặc MBR/NTFS)
//! & USB WinPE Cứu Hộ 2 phân vùng (`WINPE_BOOT` ẩn 0x1C chống virus + `USB_DATA` NTFS).

use std::path::Path;
use std::time::Duration;

use crate::models::UsbDiskInfo;
use crate::services::process_runner;

pub async fn get_usb_disks() -> Vec<UsbDiskInfo> {
    let ps = r#"
$out = @()
Get-Disk -ErrorAction SilentlyContinue | Where-Object { $_.BusType -eq 'USB' -and -not $_.IsSystem -and -not $_.IsBoot -and $_.Size -gt 1GB } | Sort-Object Number | ForEach-Object {
    $d = $_
    $letters = (Get-Partition -DiskNumber $d.Number -ErrorAction SilentlyContinue | Where-Object { $_.DriveLetter } | ForEach-Object { "$($_.DriveLetter):" }) -join ', '
    $out += @{
        DiskNumber = [int]$d.Number
        FriendlyName = [string]$d.FriendlyName
        SizeGb = [Math]::Round($d.Size / 1GB, 1)
        DriveLetters = $letters
        PartitionStyle = [string]$d.PartitionStyle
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
        .map(|v| UsbDiskInfo {
            disk_number: v["DiskNumber"].as_i64().unwrap_or(0) as i32,
            friendly_name: v["FriendlyName"].as_str().unwrap_or("USB Flash Drive").to_string(),
            size_gb: v["SizeGb"].as_f64().unwrap_or(0.0),
            drive_letters: v["DriveLetters"].as_str().unwrap_or("").to_string(),
            partition_style: v["PartitionStyle"].as_str().unwrap_or("MBR").to_string(),
        })
        .collect()
}

pub async fn create_windows_boot_usb<F>(
    disk_number: i32,
    iso_path: &Path,
    use_fat32_gpt: bool,
    log: F,
) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    if !iso_path.exists() {
        return (false, "File ISO Windows không tồn tại.".into());
    }
    let style = if use_fat32_gpt { "GPT" } else { "MBR" };
    let fs = if use_fat32_gpt { "FAT32" } else { "NTFS" };
    let iso_esc = iso_path.to_string_lossy().replace('\'', "''");

    let ps = format!(
        r#"
$ErrorActionPreference = 'Stop'
$dn = {disk_number}
$iso = '{iso_esc}'
$disk = Get-Disk -Number $dn
if ($disk.BusType -ne 'USB' -or $disk.IsSystem -or $disk.IsBoot) {{ throw 'Bao ve an toan: Khong phai o USB!' }}
Write-Host "[1/4] Xoa & khoi tao USB Disk $dn chuan {style}/{fs}..."
Clear-Disk -Number $dn -RemoveData -RemoveOEM -Confirm:$false
Initialize-Disk -Number $dn -PartitionStyle {style} -ErrorAction SilentlyContinue
$part = New-Partition -DiskNumber $dn -UseMaximumSize -AssignDriveLetter {active}
Format-Volume -Partition $part -FileSystem {fs} -NewFileSystemLabel 'WIN_BOOT' -Confirm:$false | Out-Null
$usbDrv = "$((Get-Partition -DiskNumber $dn -PartitionNumber $part.PartitionNumber).DriveLetter):"

Write-Host "[2/4] Mount file ISO..."
$img = Mount-DiskImage -ImagePath $iso -PassThru
try {{
    Start-Sleep -Milliseconds 500
    $srcDrv = "$(($img | Get-Volume | Where-Object {{ $_.DriveLetter }} | Select-Object -First 1).DriveLetter):"
    $wim = Join-Path $srcDrv 'sources\install.wim'
    if ('{fs}' -eq 'FAT32' -and (Test-Path $wim) -and (Get-Item $wim).Length -gt 4000000000) {{
        Write-Host "[3/4] install.wim > 4GB -> Copy bo cai & tu dong cat install.swm (3800 MB)..."
        robocopy.exe "$srcDrv\." "$usbDrv\." /E /XF install.wim /R:1 /W:1 /NP /NFL /NDL | Out-Null
        dism.exe /Split-Image /ImageFile:"$wim" /SWMFile:"$usbDrv\sources\install.swm" /FileSize:3800
    }} else {{
        Write-Host "[3/4] Dang chep toan bo file bo cai sang USB $usbDrv..."
        robocopy.exe "$srcDrv\." "$usbDrv\." /E /R:1 /W:1 /NP /NFL /NDL | Out-Null
    }}
    if ('{fs}' -eq 'NTFS' -and (Test-Path "$srcDrv\boot\bootsect.exe")) {{
        Write-Host "[4/4] Ghi MBR Bootsector (bootsect /nt60)..."
        & "$srcDrv\boot\bootsect.exe" /nt60 "$usbDrv" /force /mbr | Out-Null
    }}
}} finally {{
    Dismount-DiskImage -ImagePath $iso -ErrorAction SilentlyContinue | Out-Null
}}
Write-Host "HOAN TAT TAO USB BOOT WINDOWS!"
"#,
        active = if use_fat32_gpt { "" } else { "-IsActive" }
    );

    let r = process_runner::run_powershell(&ps, log, Duration::from_secs(1800)).await;
    if r.success() {
        (true, format!("✓ Đã tạo USB Boot Windows ({}/{}) thành công trên Disk {}!", style, fs, disk_number))
    } else {
        (false, format!("Lỗi tạo USB Boot: {}", r.stderr))
    }
}

pub async fn create_dual_partition_winpe_usb<F>(
    disk_number: i32,
    winpe_iso: &Path,
    optional_win_iso: Option<&Path>,
    log: F,
) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    if !winpe_iso.exists() {
        return (false, "File ISO WinPE Cứu Hộ không tồn tại.".into());
    }
    let iso_mb = (std::fs::metadata(winpe_iso).map(|m| m.len()).unwrap_or(1_500_000_000) / 1_048_576) as i64;
    let boot_mb = (iso_mb + 600).clamp(3072, 24576);
    let pe_esc = winpe_iso.to_string_lossy().replace('\'', "''");
    let win_esc = optional_win_iso
        .map(|p| p.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();

    let ps = format!(
        r#"
$ErrorActionPreference = 'Stop'
$dn = {disk_number}
$peIso = '{pe_esc}'
$winIso = '{win_esc}'
$bootMb = {boot_mb}
$disk = Get-Disk -Number $dn
if ($disk.BusType -ne 'USB' -or $disk.IsSystem -or $disk.IsBoot) {{ throw 'Bao ve an toan: Khong phai o USB!' }}
Write-Host "[1/5] Xoa & khoi tao MBR 2 phan vung (WINPE_BOOT ${{bootMb}}MB + USB_DATA NTFS)..."
Clear-Disk -Number $dn -RemoveData -RemoveOEM -Confirm:$false
Initialize-Disk -Number $dn -PartitionStyle MBR -ErrorAction SilentlyContinue
$p1 = New-Partition -DiskNumber $dn -Size ($bootMb * 1MB) -IsActive -AssignDriveLetter
Format-Volume -Partition $p1 -FileSystem FAT32 -NewFileSystemLabel 'WINPE_BOOT' -Confirm:$false | Out-Null
$p2 = New-Partition -DiskNumber $dn -UseMaximumSize -AssignDriveLetter
Format-Volume -Partition $p2 -FileSystem NTFS -NewFileSystemLabel 'USB_DATA' -Confirm:$false | Out-Null
$bootDrv = "$((Get-Partition -DiskNumber $dn -PartitionNumber $p1.PartitionNumber).DriveLetter):"
$dataDrv = "$((Get-Partition -DiskNumber $dn -PartitionNumber $p2.PartitionNumber).DriveLetter):"

Write-Host "[2/5] Chep WinPE Cuu Ho vao phan vung $bootDrv..."
$img = Mount-DiskImage -ImagePath $peIso -PassThru
try {{
    Start-Sleep -Milliseconds 500
    $srcDrv = "$(($img | Get-Volume | Where-Object {{ $_.DriveLetter }} | Select-Object -First 1).DriveLetter):"
    robocopy.exe "$srcDrv\." "$bootDrv\." /E /R:1 /W:1 /NP /NFL /NDL | Out-Null
    if (Test-Path "$srcDrv\boot\bootsect.exe") {{ & "$srcDrv\boot\bootsect.exe" /nt60 "$bootDrv" /force /mbr | Out-Null }}
}} finally {{
    Dismount-DiskImage -ImagePath $peIso -ErrorAction SilentlyContinue | Out-Null
}}

if ($winIso -and (Test-Path $winIso)) {{
    Write-Host "[3/5] Chep bo cai Windows ISO vao $dataDrv\ISO_Windows..."
    $destDir = "$dataDrv\ISO_Windows"
    New-Item -ItemType Directory -Path $destDir -Force | Out-Null
    Copy-Item -LiteralPath $winIso -Destination $destDir -Force
}}

Write-Host "[4/5] Tu dong AN phan vung WINPE_BOOT (ID 0x1C) chong virus..."
$p1Num = $p1.PartitionNumber
Remove-PartitionAccessPath -DiskNumber $dn -PartitionNumber $p1Num -AccessPath "$bootDrv\" -ErrorAction SilentlyContinue
@"
select disk $dn
select partition $p1Num
set id=1c override
exit
"@ | diskpart.exe | Out-Null
Write-Host "[5/5] HOAN TAT USB WINPE 2 PHAN VUNG AN!"
"#
    );

    let r = process_runner::run_powershell(&ps, log, Duration::from_secs(1800)).await;
    if r.success() {
        (true, format!("✓ Đã tạo USB WinPE 2 phân vùng (WINPE_BOOT ẩn 0x1C + USB_DATA NTFS) trên Disk {}!", disk_number))
    } else {
        (false, format!("Lỗi tạo USB WinPE: {}", r.stderr))
    }
}

pub async fn toggle_winpe_boot_visibility<F>(disk_number: i32, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let ps = format!(
        r#"
$ErrorActionPreference = 'Stop'
$dn = {disk_number}
$p1 = Get-Partition -DiskNumber $dn | Sort-Object PartitionNumber | Select-Object -First 1
if (-not $p1) {{ throw 'Khong tim thay phan vung 1 tren USB.' }}
$isHidden = ($p1.MbrType -eq 28) -or (-not $p1.DriveLetter)
if ($isHidden) {{
    @"
select disk $dn
select partition $($p1.PartitionNumber)
set id=0c override
exit
"@ | diskpart.exe | Out-Null
    Update-Disk -Number $dn
    Add-PartitionAccessPath -DiskNumber $dn -PartitionNumber $p1.PartitionNumber -AssignDriveLetter
    $dl = (Get-Partition -DiskNumber $dn -PartitionNumber $p1.PartitionNumber).DriveLetter
    Write-Host "TOGGLE_RESULT=SHOWN:${{dl}}:"
}} else {{
    $dl = $p1.DriveLetter
    Remove-PartitionAccessPath -DiskNumber $dn -PartitionNumber $p1.PartitionNumber -AccessPath "${{dl}}:\" -ErrorAction SilentlyContinue
    @"
select disk $dn
select partition $($p1.PartitionNumber)
set id=1c override
exit
"@ | diskpart.exe | Out-Null
    Write-Host "TOGGLE_RESULT=HIDDEN"
}}
"#
    );
    let r = process_runner::run_powershell(&ps, log, Duration::from_secs(30)).await;
    if r.stdout.contains("TOGGLE_RESULT=SHOWN:") {
        (true, "✓ Đã HIỆN phân vùng WINPE_BOOT (ID 0x0C) để bạn chỉnh sửa file!".into())
    } else if r.stdout.contains("TOGGLE_RESULT=HIDDEN") {
        (true, "✓ Đã ẨN phân vùng WINPE_BOOT (ID 0x1C) chống virus xóa nhầm!".into())
    } else {
        (false, format!("Không đổi được trạng thái Ẩn/Hiện: {}", r.stderr))
    }
}
