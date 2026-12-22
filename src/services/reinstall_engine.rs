//! Engine Cài Lại Windows 1-Click chuẩn WinToHDD (BFOS):
//! - Hỗ trợ cả chế độ Dry-Run mô phỏng an toàn & Real Mode cài thật.
//! - Tự tách phân vùng đệm `AUTOWIN_BFOS` từ ổ C: nếu máy chỉ có 1 ổ.
//! - Chèn `autounattend.xml`, `AutoWin_Optimizer.ps1`, `AutoWin_InstallSoftwares.ps1`, `Deploy-WinPE.cmd`.
//! - Bơm Storage/VMD/NVMe driver vào `boot.wim` và đăng ký `/bootsequence {GUID} /addfirst` chạy WinPE 1 lần duy nhất.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use regex::Regex;

use crate::models::{OptimizerOptions, ReinstallPlan, ReinstallProgress, SoftwareItem};
use crate::services::{optimizer, process_runner, software_installer, unattend};

fn write_utf8_bom(path: &Path, content: &str) -> std::io::Result<()> {
    let mut bytes = Vec::with_capacity(content.len() + 3);
    bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    bytes.extend_from_slice(content.as_bytes());
    fs::write(path, bytes)
}

fn write_utf16le_bom(path: &Path, content: &str) -> std::io::Result<()> {
    let mut bytes = Vec::with_capacity(content.len() * 2 + 2);
    bytes.extend_from_slice(&[0xFF, 0xFE]);
    for u in content.encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    fs::write(path, bytes)
}

pub fn generate_setup_complete_cmd() -> String {
    r#"@echo off
if exist "C:\Windows\Setup\Scripts\AutoWin_FirstLogon.cmd" (
    schtasks /Create /TN "AllTechAutoWinPostInstall" /XML "C:\Windows\Setup\Scripts\AutoWin_PostInstallTask.xml" /F >nul 2>&1
)
exit /b 0
"#
    .to_string()
}

pub fn generate_first_logon_cmd() -> String {
    r#"@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\Windows\Setup\Scripts\AutoWin_PostInstall.ps1"
exit /b 0
"#
    .to_string()
}

pub fn generate_post_install_task_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <Delay>PT8S</Delay>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <GroupId>S-1-5-32-544</GroupId>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>cmd.exe</Command>
      <Arguments>/c C:\Windows\Setup\Scripts\AutoWin_FirstLogon.cmd</Arguments>
    </Exec>
  </Actions>
</Task>
"#
    .to_string()
}

pub fn generate_cleanup_bfos_ps1(session_id: &str, bfos_folder: &str, is_auto_split: bool) -> String {
    format!(
        r#"# AllTechnician — 5-Layer Safe BFOS Cleanup & Auto-Split Partition Re-Merge
$ErrorActionPreference = 'SilentlyContinue'
$SessionId = '{session_id}'
$BfosFolder = '{bfos_folder}'
$IsAutoSplit = ${is_auto_split}

# 1. Xoa muc WinPE cu khoi BCD
$bcd = (bcdedit.exe /enum all) -join "`n"
$blocks = $bcd -split "`r?`n`r?`n"
foreach ($b in $blocks) {{
    if ($b -match 'AllTechnician WinPE|Monbeo AutoWin 1Click WinPE') {{
        if ($b -match 'identifier\s+(\{{[0-9a-fA-F\-]+\}})') {{
            bcdedit.exe /delete $Matches[1] /f | Out-Null
        }}
    }}
}}

# 2. Tim o chua AutoWin_BFOS.tag dung SESSION
$bfosLetter = $null
foreach ($d in [System.IO.DriveInfo]::GetDrives()) {{
    if ($d.IsReady -and $d.DriveType -eq 'Fixed') {{
        $tag = Join-Path $d.Name "$BfosFolder\AutoWin_BFOS.tag"
        if (Test-Path $tag) {{
            $txt = Get-Content $tag -Raw
            if ($txt -match "SESSION=$SessionId") {{
                $bfosLetter = $d.Name.Substring(0, 1)
                break
            }}
        }}
    }}
}}

if ($bfosLetter) {{
    $bfosDir = "${{bfosLetter}}:\$BfosFolder"
    $flagFile = Join-Path $bfosDir "AutoWin_AutoSplit_$SessionId.flag"
    $canMerge = $false
    if ($IsAutoSplit -and (Test-Path $flagFile)) {{
        $vol = Get-Volume -DriveLetter $bfosLetter
        $bfosPart = Get-Partition -DriveLetter $bfosLetter
        $sysLetter = $env:SystemDrive.Substring(0, 1)
        $sysPart = Get-Partition -DriveLetter $sysLetter
        $allowed = @($BfosFolder, 'AutoWin_BFOS', 'System Volume Information', '$RECYCLE.BIN', 'DumpStack.log.tmp', 'pagefile.sys')
        $extra = Get-ChildItem -LiteralPath "${{bfosLetter}}:\" -Force | Where-Object {{ $allowed -notcontains $_.Name }}
        if ($vol.FileSystemLabel -eq 'AUTOWIN_BFOS' -and $bfosPart.DiskNumber -eq $sysPart.DiskNumber -and $bfosPart.Offset -gt $sysPart.Offset -and -not $extra) {{
            $canMerge = $true
        }}
    }}
    Remove-Item -LiteralPath $bfosDir -Recurse -Force
    if ($canMerge) {{
        Remove-Partition -DriveLetter $bfosLetter -Confirm:$false
        Start-Sleep -Seconds 1
        $sysLetter = $env:SystemDrive.Substring(0, 1)
        $maxSize = (Get-PartitionSupportedSize -DriveLetter $sysLetter).SizeMax
        if ($maxSize -gt (Get-Partition -DriveLetter $sysLetter).Size) {{
            Resize-Partition -DriveLetter $sysLetter -Size $maxSize
        }}
    }}
}}
"#,
        is_auto_split = if is_auto_split { "true" } else { "false" }
    )
}

pub fn generate_post_install_ps1(plan: &ReinstallPlan) -> String {
    let apply_opt = if plan.apply_optimizer_on_first_logon { "true" } else { "false" };
    let install_apps = if plan.install_softwares_on_first_logon { "true" } else { "false" };
    let cleanup = if plan.auto_cleanup_bfos_after_install { "true" } else { "false" };
    let lang = plan.post_install_language_code.trim();

    format!(
        r#"# AllTechnician — Post-Install Orchestrator
$ErrorActionPreference = 'Continue'
$doneFlag = 'C:\Windows\Setup\Scripts\AutoWin_AllDone.flag'
if (Test-Path $doneFlag) {{ exit 0 }}

# Khoi phuc Windows Update service sau OOBE
Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\wuauserv' -Name Start -Value 3 -ErrorAction SilentlyContinue
Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate' -Name DoNotConnectToWindowsUpdateInternetLocations -ErrorAction SilentlyContinue

if (${apply_opt} -and (Test-Path 'C:\Windows\Setup\Scripts\AutoWin_Optimizer.ps1')) {{
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File 'C:\Windows\Setup\Scripts\AutoWin_Optimizer.ps1'
}}

if ('{lang}' -ne '') {{
    $lxpMap = @{{ 'vi-VN'='9P0W68X0XZPT'; 'en-US'='9PDSCC711RVF'; 'zh-CN'='9NRMNT6GMZ70'; 'ja-JP'='9N1W692FV4S1'; 'ko-KR'='9N4TXPCVRNGF' }}
    if ($lxpMap.ContainsKey('{lang}')) {{
        winget install --id $lxpMap['{lang}'] --source msstore --accept-package-agreements --accept-source-agreements 2>$null
    }}
    Set-WinUILanguageOverride -Language '{lang}' -ErrorAction SilentlyContinue
    Set-SystemPreferredUILanguage -Language '{lang}' -ErrorAction SilentlyContinue
}}

if (${install_apps} -and (Test-Path 'C:\Windows\Setup\Scripts\AutoWin_InstallSoftwares.ps1')) {{
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File 'C:\Windows\Setup\Scripts\AutoWin_InstallSoftwares.ps1'
}}

if (${cleanup} -and (Test-Path 'C:\Windows\Setup\Scripts\AutoWin_CleanupBfos.ps1')) {{
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File 'C:\Windows\Setup\Scripts\AutoWin_CleanupBfos.ps1'
}}

Set-Content -Path $doneFlag -Value 'DONE'
schtasks /Delete /TN "AllTechAutoWinPostInstall" /F 2>$null
Remove-Item 'C:\Windows\Panther\Unattend.xml' -Force -ErrorAction SilentlyContinue
"#
    )
}

pub fn generate_deploy_winpe_cmd(plan: &ReinstallPlan, session_id: &str, bfos_folder: &str) -> String {
    let fw_mode = if plan.firmware_type.eq_ignore_ascii_case("UEFI") {
        "UEFI"
    } else {
        "BIOS"
    };
    let netfx_block = if plan.enable_dotnet35_offline && !plan.is_windows7() {
        r#"if exist "%BFOS_DIR%\sxs" (
    echo [*] Dang bat .NET Framework 3.5 Offline...
    dism.exe /Image:%TARGET_DRV%\ /Enable-Feature /FeatureName:NetFx3 /All /LimitAccess /Source:"%BFOS_DIR%\sxs" /ScratchDir:"%SCRATCH_DIR%"
)"#
    } else {
        ""
    };
    let drv_block = if (plan.backup_current_drivers || !plan.extra_drivers_folder.trim().is_empty())
        && !plan.is_windows7()
    {
        r#"if exist "%BFOS_DIR%\Drivers" (
    echo [*] Dang bom Driver vao Windows moi...
    dism.exe /Image:%TARGET_DRV%\ /Add-Driver /Driver:"%BFOS_DIR%\Drivers" /Recurse /ScratchDir:"%SCRATCH_DIR%"
)"#
    } else {
        ""
    };

    format!(
        r#"@echo off
title AllTechnician — WinPE Auto Deployment
call wpeinit
ping 127.0.0.1 -n 4 >nul

set "BFOS_DRV="
set "BFOS_DIR="
set "TARGET_DRV="

for %%D in (C D E F G H I J K L M N O P Q R S T U V W Y Z) do (
    if exist "%%D:\{bfos_folder}\AutoWin_BFOS.tag" (
        set "BFOS_DRV=%%D:"
        set "BFOS_DIR=%%D:\{bfos_folder}"
    )
    if exist "%%D:\AutoWin_Target_{session_id}.tag" (
        set "TARGET_DRV=%%D:"
    )
)

if "%BFOS_DIR%"=="" (
    echo [LOI] Khong tim thay thu muc dem BFOS! Khoi dong lai Windows cu...
    ping 127.0.0.1 -n 6 >nul
    wpeutil reboot
    exit /b 1
)
if "%TARGET_DRV%"=="" (
    echo [LOI] Khong tim thay phan vung dich an toan! Khoi dong lai Windows cu...
    ping 127.0.0.1 -n 6 >nul
    wpeutil reboot
    exit /b 1
)
if /I "%TARGET_DRV%"=="%BFOS_DRV%" (
    echo [LOI] Phan vung dich trung voi phan vung BFOS! Huy bo de bao toan du lieu.
    ping 127.0.0.1 -n 6 >nul
    wpeutil reboot
    exit /b 1
)

set "IMG_FILE=%BFOS_DIR%\install.wim"
if not exist "%IMG_FILE%" set "IMG_FILE=%BFOS_DIR%\install.esd"
set "SCRATCH_DIR=%BFOS_DIR%\Scratch"
mkdir "%SCRATCH_DIR%" >nul 2>&1

echo [*] Kiem tra tinh toan ven bo cai...
dism.exe /English /Get-WimInfo /WimFile:"%IMG_FILE%" /Index:{img_idx}
if errorlevel 1 (
    echo [LOI] Bo cai bi loi! Huy bo an toan...
    ping 127.0.0.1 -n 6 >nul
    wpeutil reboot
    exit /b 1
)

echo [*] Dinh dang nhanh phan vung dich %TARGET_DRV% (NTFS)...
format %TARGET_DRV% /FS:NTFS /Q /Y /V:Windows

echo [*] Dang bung Windows (Index {img_idx}) vao %TARGET_DRV%\ ...
dism.exe /Apply-Image /ImageFile:"%IMG_FILE%" /Index:{img_idx} /ApplyDir:%TARGET_DRV%\ /ScratchDir:"%SCRATCH_DIR%"
if errorlevel 1 (
    echo [LOI] DISM Apply-Image that bai!
    pause
    wpeutil reboot
    exit /b 1
)

echo [*] Chen autounattend.xml va PostInstall scripts...
mkdir "%TARGET_DRV%\Windows\Panther" >nul 2>&1
copy /Y "%BFOS_DIR%\autounattend.xml" "%TARGET_DRV%\Windows\Panther\Unattend.xml" >nul
mkdir "%TARGET_DRV%\Windows\Setup\Scripts" >nul 2>&1
xcopy /E /Y /I "%BFOS_DIR%\PostInstall\*" "%TARGET_DRV%\Windows\Setup\Scripts\" >nul

{netfx_block}
{drv_block}

echo [*] Tao lai Bootloader chuan {fw_mode}...
bcdboot.exe %TARGET_DRV%\Windows /f {fw_mode} /c
if errorlevel 1 bcdboot.exe %TARGET_DRV%\Windows /f {fw_mode}
if errorlevel 1 bcdboot.exe %TARGET_DRV%\Windows
bcdedit.exe /set {{default}} testsigning off >nul 2>&1

rmdir /S /Q "%SCRATCH_DIR%" >nul 2>&1
echo [*] HOAN TAT! Tu dong khoi dong lai vao Windows moi sau 5 giay...
ping 127.0.0.1 -n 6 >nul
wpeutil reboot
"#,
        img_idx = plan.image_index
    )
}

/// Thực thi quy trình cài đặt Windows 1-Click (Dry-Run hoặc Real Mode).
pub async fn execute_reinstall<F>(
    plan: &mut ReinstallPlan,
    opt: &OptimizerOptions,
    softwares: &[SoftwareItem],
    base_dir: &Path,
    mut on_progress: F,
) -> (bool, PathBuf, String)
where
    F: FnMut(ReinstallProgress) + Send,
{
    plan.enable_dotnet35_offline = opt.enable_dot_net35;
    let session_id = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let bfos_folder_name = "AutoWin_BFOS";

    let mut report = |step: i32, pct: f32, status: &str, log: Option<String>| {
        on_progress(ReinstallProgress {
            step_index: step,
            total_steps: 7,
            percent: pct,
            status_text: status.to_string(),
            log_line: log,
        });
    };

    // Bước 1: Chuẩn bị thư mục BFOS (hoặc DryRun_Staging)
    let bfos_dir = if plan.is_dry_run {
        base_dir
            .join("DryRun_Staging")
            .join(format!("Session_{}", session_id))
    } else {
        if plan.auto_split_c_for_bfos {
            report(
                1,
                8.0,
                "Đang tự động tách phân vùng đệm AUTOWIN_BFOS từ ổ C:...",
                Some("→ Tách phân vùng tạm AUTOWIN_BFOS...".to_string()),
            );
            let split_gb = plan.auto_split_size_gb.clamp(12, 28);
            let (ok, new_drv, msg) = crate::services::partition_manager::split_partition(
                &plan.target_drive,
                split_gb,
                "AUTOWIN_BFOS",
                |_| {},
            )
            .await;
            if !ok || new_drv.is_empty() {
                return (
                    false,
                    base_dir.to_path_buf(),
                    format!("Không thể tách phân vùng đệm BFOS: {}", msg),
                );
            }
            plan.staging_drive = new_drv;
        }
        PathBuf::from(format!("{}\\{}", plan.staging_drive, bfos_folder_name))
    };

    let post_dir = bfos_dir.join("PostInstall");
    let drivers_dir = bfos_dir.join("Drivers");
    if let Err(e) = fs::create_dir_all(&post_dir).and_then(|_| fs::create_dir_all(&drivers_dir)) {
        return (
            false,
            bfos_dir,
            format!("Không thể tạo thư mục đệm BFOS: {}", e),
        );
    }

    // Bước 2: Sinh toàn bộ 10 file kịch bản triển khai
    report(
        2,
        22.0,
        "Đang sinh autounattend.xml & bộ script hậu cài đặt...",
        Some(format!("✓ Thư mục phiên làm việc: {}", bfos_dir.display())),
    );

    let unattend_xml = unattend::generate_autounattend_xml(plan);
    let opt_ps1 = optimizer::generate_optimizer_script(opt);
    let sw_ps1 = software_installer::build_auto_install_script(softwares, 600);
    let cleanup_ps1 = generate_cleanup_bfos_ps1(&session_id, bfos_folder_name, plan.auto_split_c_for_bfos);
    let post_ps1 = generate_post_install_ps1(plan);
    let task_xml = generate_post_install_task_xml();
    let first_cmd = generate_first_logon_cmd();
    let setup_cmd = generate_setup_complete_cmd();
    let deploy_cmd = generate_deploy_winpe_cmd(plan, &session_id, bfos_folder_name);

    let _ = fs::write(bfos_dir.join("autounattend.xml"), unattend_xml.as_bytes());
    let _ = write_utf8_bom(&post_dir.join("AutoWin_Optimizer.ps1"), &opt_ps1);
    let _ = write_utf8_bom(&post_dir.join("AutoWin_InstallSoftwares.ps1"), &sw_ps1);
    let _ = write_utf8_bom(&post_dir.join("AutoWin_CleanupBfos.ps1"), &cleanup_ps1);
    let _ = write_utf8_bom(&post_dir.join("AutoWin_PostInstall.ps1"), &post_ps1);
    let _ = write_utf16le_bom(&post_dir.join("AutoWin_PostInstallTask.xml"), &task_xml);
    let _ = fs::write(post_dir.join("AutoWin_FirstLogon.cmd"), first_cmd.as_bytes());
    let _ = fs::write(post_dir.join("SetupComplete.cmd"), setup_cmd.as_bytes());
    let _ = fs::write(bfos_dir.join("Deploy-WinPE.cmd"), deploy_cmd.as_bytes());
    let tag_content = format!(
        "SESSION={}\r\nTARGET={}\r\nINDEX={}\r\nMODE={}\r\nAUTOSPLIT={}\r\n",
        session_id,
        plan.target_drive,
        plan.image_index,
        if plan.is_dry_run { "DRYRUN" } else { "REAL" },
        if plan.auto_split_c_for_bfos { "1" } else { "0" }
    );
    let _ = fs::write(bfos_dir.join("AutoWin_BFOS.tag"), tag_content.as_bytes());
    if plan.auto_split_c_for_bfos {
        let _ = fs::write(
            bfos_dir.join(format!("AutoWin_AutoSplit_{}.flag", session_id)),
            b"AUTOSPLIT",
        );
    }

    // Chế độ DRY-RUN AN TOÀN
    if plan.is_dry_run {
        report(3, 45.0, "[DRY-RUN] Kiểm tra cấu trúc autounattend.xml & kịch bản...", Some("✓ Đã xuất đầy đủ autounattend.xml, Optimizer.ps1, InstallSoftwares.ps1, Deploy-WinPE.cmd.".to_string()));
        tokio::time::sleep(Duration::from_millis(300)).await;
        report(5, 75.0, "[DRY-RUN] Mô phỏng trích xuất boot.wim & đăng ký BCD WinPE...", Some("✓ [AN TOÀN] Không chạm ổ đĩa thật và không sửa BCD hệ thống.".to_string()));
        tokio::time::sleep(Duration::from_millis(300)).await;
        report(7, 100.0, "✓ Hoàn tất DRY-RUN an toàn!", Some(format!("✓ Mở thư mục kịch bản tại: {}", bfos_dir.display())));
        return (
            true,
            bfos_dir.clone(),
            format!("Hoàn tất mô phỏng DRY-RUN an toàn! Toàn bộ script đã xuất tại:\n{}", bfos_dir.display()),
        );
    }

    // CHẾ ĐỘ CÀI THẬT (REAL MODE)
    let src_path = Path::new(&plan.source_image_path);
    if !src_path.exists() {
        return (false, bfos_dir, "File bộ cài ISO/WIM/ESD không tồn tại.".to_string());
    }
    if plan.target_drive.eq_ignore_ascii_case(&plan.staging_drive) {
        return (
            false,
            bfos_dir,
            "Phân vùng đích và phân vùng đệm BFOS không được trùng nhau! Hãy bật tùy chọn tự tách ổ C:.".to_string(),
        );
    }

    // Ghi file cờ chống format nhầm lên phân vùng đích
    let target_tag = PathBuf::from(format!(
        "{}\\AutoWin_Target_{}.tag",
        plan.target_drive, session_id
    ));
    let _ = fs::write(
        &target_tag,
        format!("ALLTECH_TARGET={}\r\nDRIVE={}\r\n", session_id, plan.target_drive),
    );

    // Bước 3: Trích xuất bộ cài từ ISO (hoặc copy WIM/ESD)
    report(3, 38.0, "Đang trích xuất install.wim/esd, boot.wim & boot.sdi...", Some("→ Mount ISO và trích xuất lõi bộ cài sang BFOS...".to_string()));
    let extract_ps = format!(
        r#"
$src = '{}'
$dest = '{}'
$isWin7 = ${}
if ($src -match '\.iso$') {{
    $img = Mount-DiskImage -ImagePath $src -PassThru -ErrorAction Stop
    try {{
        Start-Sleep -Milliseconds 400
        $vol = ($img | Get-Volume | Where-Object {{ $_.DriveLetter }} | Select-Object -First 1)
        $d = "$($vol.DriveLetter):"
        foreach ($f in @('sources\install.wim','sources\install.esd','sources\boot.wim','boot\boot.sdi')) {{
            $p = Join-Path $d $f
            if (Test-Path $p) {{
                $leaf = Split-Path $p -Leaf
                Copy-Item -LiteralPath $p -Destination (Join-Path $dest $leaf) -Force
            }}
        }}
        $sxs = Join-Path $d 'sources\sxs'
        if (Test-Path $sxs) {{
            New-Item -ItemType Directory -Path (Join-Path $dest 'sxs') -Force | Out-Null
            Get-ChildItem $sxs -Filter '*netfx3*.cab' | Copy-Item -Destination (Join-Path $dest 'sxs') -Force
        }}
    }} finally {{
        Dismount-DiskImage -ImagePath $src -ErrorAction SilentlyContinue | Out-Null
    }}
}} else {{
    $leaf = if ($src -match '\.esd$') {{ 'install.esd' }} else {{ 'install.wim' }}
    Copy-Item -LiteralPath $src -Destination (Join-Path $dest $leaf) -Force
}}
if ($isWin7 -or -not (Test-Path (Join-Path $dest 'boot.wim'))) {{
    $winre = 'C:\Windows\System32\Recovery\Winre.wim'
    if (Test-Path $winre) {{ Copy-Item $winre (Join-Path $dest 'boot.wim') -Force }}
}}
if (-not (Test-Path (Join-Path $dest 'boot.sdi'))) {{
    $hostSdi = 'C:\Windows\System32\boot.sdi'
    if (Test-Path $hostSdi) {{ Copy-Item $hostSdi (Join-Path $dest 'boot.sdi') -Force }}
}}
"#,
        plan.source_image_path.replace('\'', "''"),
        bfos_dir.to_string_lossy().replace('\'', "''"),
        if plan.is_windows7() { "true" } else { "false" }
    );
    let ext_res = process_runner::run_powershell(&extract_ps, |_| {}, Duration::from_secs(600)).await;
    if !ext_res.success() {
        return (
            false,
            bfos_dir,
            format!("Lỗi trích xuất bộ cài sang BFOS: {}", ext_res.stderr),
        );
    }

    // Bước 4: Sao lưu Driver máy hiện tại nếu được chọn (bỏ qua nếu cài Win 7 từ Win 10/11)
    if plan.backup_current_drivers && !plan.is_windows7() {
        report(4, 58.0, "Đang sao lưu Driver hệ thống bằng DISM...", Some("→ dism /Online /Export-Driver...".to_string()));
        let arg = format!("/Destination:{}", drivers_dir.display());
        let _ = process_runner::run_process(
            "dism.exe",
            &["/Online", "/Export-Driver", &arg],
            |_| {},
            Duration::from_secs(600),
        )
        .await;
    }

    // Bước 5: Mount boot.wim, chèn Deploy-WinPE.cmd + winpeshl.ini + Storage Drivers
    report(5, 76.0, "Đang cấu hình WinPE (boot.wim) & chèn kịch bản tự động...", Some("→ Mount boot.wim và chèn winpeshl.ini...".to_string()));
    let mount_dir = bfos_dir.join("WinPE_Mount");
    let _ = fs::create_dir_all(&mount_dir);
    let boot_wim = bfos_dir.join("boot.wim");
    let info_arg = format!("/WimFile:{}", boot_wim.display());
    let wim_info = process_runner::run_process("dism.exe", &["/English", "/Get-WimInfo", &info_arg], |_| {}, Duration::from_secs(30)).await;
    let boot_idx = if wim_info.stdout.contains("Index : 2") { "/Index:2" } else { "/Index:1" };

    let m_img = format!("/ImageFile:{}", boot_wim.display());
    let m_dir = format!("/MountDir:{}", mount_dir.display());
    let m_res = process_runner::run_process("dism.exe", &["/English", "/Mount-Image", &m_img, boot_idx, &m_dir], |_| {}, Duration::from_secs(300)).await;
    if !m_res.success() {
        return (false, bfos_dir, format!("Không thể Mount boot.wim: {}", m_res.stderr));
    }

    let sys32 = mount_dir.join("Windows").join("System32");
    let _ = fs::copy(bfos_dir.join("Deploy-WinPE.cmd"), sys32.join("Deploy-WinPE.cmd"));
    let winpeshl = "[LaunchApps]\r\n%SYSTEMROOT%\\system32\\wpeinit.exe\r\n%SYSTEMROOT%\\system32\\cmd.exe, /c \"%SYSTEMDRIVE%\\Windows\\System32\\Deploy-WinPE.cmd\"\r\n";
    let _ = fs::write(sys32.join("winpeshl.ini"), winpeshl.as_bytes());

    if !plan.extra_drivers_folder.trim().is_empty() && Path::new(&plan.extra_drivers_folder).exists() {
        let img_arg = format!("/Image:{}", mount_dir.display());
        let drv_arg = format!("/Driver:{}", plan.extra_drivers_folder);
        let _ = process_runner::run_process("dism.exe", &["/English", &img_arg, "/Add-Driver", &drv_arg, "/Recurse", "/ForceUnsigned"], |_| {}, Duration::from_secs(300)).await;
    }

    let um_res = process_runner::run_process("dism.exe", &["/English", "/Unmount-Image", &m_dir, "/Commit"], |_| {}, Duration::from_secs(300)).await;
    if !um_res.success() {
        let _ = process_runner::run_process("dism.exe", &["/English", "/Unmount-Image", &m_dir, "/Discard"], |_| {}, Duration::from_secs(120)).await;
        return (false, bfos_dir, format!("Lỗi lưu boot.wim (/Commit): {}", um_res.stderr));
    }

    // Bước 6: Đăng ký BCD boot WinPE 1 lần duy nhất (/bootsequence)
    report(6, 90.0, "Đang đăng ký mục khởi động WinPE 1 lần vào BCD...", Some("→ Cấu hình bcdedit /bootsequence...".to_string()));
    if let Err(e) = configure_bcd_boot_once(&plan.staging_drive, bfos_folder_name, &plan.firmware_type).await {
        return (false, bfos_dir, format!("Lỗi cấu hình BCD WinPE: {}", e));
    }

    // Bước 7: Hoàn tất & khởi động lại nếu bật AutoReboot
    report(7, 100.0, "✓ Đã sẵn sàng cài đặt Windows trong WinPE!", Some("✓ Hoàn tất chuẩn bị BFOS + WinPE!".to_string()));
    if plan.auto_reboot_to_winpe {
        let _ = process_runner::run_process(
            "shutdown.exe",
            &["/r", "/t", "5", "/c", "AllTechnician: Tu dong khoi dong lai vao WinPE sau 5 giay..."],
            |_| {},
            Duration::from_secs(10),
        )
        .await;
    }

    (
        true,
        bfos_dir,
        "✓ Hoàn tất chuẩn bị WinPE 1-Click! Máy sẽ khởi động thẳng vào WinPE để tự động cài mới Windows.".to_string(),
    )
}

async fn configure_bcd_boot_once(staging_drive: &str, bfos_folder: &str, firmware_type: &str) -> anyhow::Result<()> {
    let cur = process_runner::run_process("bcdedit.exe", &["/enum", "{current}"], |_| {}, Duration::from_secs(15)).await;
    let winload = if cur.stdout.to_ascii_lowercase().contains("winload.exe") {
        r"\Windows\System32\boot\winload.exe"
    } else if cur.stdout.to_ascii_lowercase().contains("winload.efi") {
        r"\Windows\System32\boot\winload.efi"
    } else if firmware_type.eq_ignore_ascii_case("UEFI") {
        r"\Windows\System32\boot\winload.efi"
    } else {
        r"\Windows\System32\boot\winload.exe"
    };

    let _ = process_runner::run_process("bcdedit.exe", &["/create", "{ramdiskoptions}", "/d", "AllTechnician Ramdisk"], |_| {}, Duration::from_secs(15)).await;
    let part_arg = format!("partition={}", staging_drive);
    let sdi_arg = format!(r"\{}\boot.sdi", bfos_folder);
    process_runner::run_process("bcdedit.exe", &["/set", "{ramdiskoptions}", "ramdisksdidevice", &part_arg], |_| {}, Duration::from_secs(15)).await;
    process_runner::run_process("bcdedit.exe", &["/set", "{ramdiskoptions}", "ramdisksdipath", &sdi_arg], |_| {}, Duration::from_secs(15)).await;

    let created = process_runner::run_process("bcdedit.exe", &["/create", "/d", "AllTechnician WinPE", "/application", "osloader"], |_| {}, Duration::from_secs(15)).await;
    let guid_re = Regex::new(r"\{[0-9a-fA-F\-]+\}").unwrap();
    let guid = guid_re
        .find(&created.stdout)
        .map(|m| m.as_str().to_string())
        .ok_or_else(|| anyhow::anyhow!("Không lấy được GUID mới từ bcdedit: {}", created.stderr))?;

    let ramdisk_spec = format!(r"ramdisk=[{}]\{}\boot.wim,{{ramdiskoptions}}", staging_drive, bfos_folder);
    for args in [
        vec!["/set", &guid, "device", &ramdisk_spec],
        vec!["/set", &guid, "osdevice", &ramdisk_spec],
        vec!["/set", &guid, "path", winload],
        vec!["/set", &guid, "systemroot", r"\Windows"],
        vec!["/set", &guid, "detecthal", "yes"],
        vec!["/set", &guid, "winpe", "yes"],
        vec!["/bootsequence", &guid, "/addfirst"],
    ] {
        let r = process_runner::run_process("bcdedit.exe", &args, |_| {}, Duration::from_secs(15)).await;
        if !r.success() {
            anyhow::bail!("bcdedit thất bại ({:?}): {}", args, r.stderr);
        }
    }
    let _ = process_runner::run_process("bcdedit.exe", &["/set", &guid, "inherit", "{bootloadersettings}"], |_| {}, Duration::from_secs(15)).await;
    Ok(())
}
