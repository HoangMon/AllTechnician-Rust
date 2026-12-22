//! Sinh script PowerShell tối ưu hóa 19 tinh chỉnh Windows (`AutoWin_Optimizer.ps1`).

use crate::models::OptimizerOptions;

pub fn generate_optimizer_script(opt: &OptimizerOptions) -> String {
    let mut s = String::from(
        r#"# AllTechnician (Rust) — Windows Optimizer Script (19 Tweaks)
$ErrorActionPreference = 'SilentlyContinue'
$ProgressPreference = 'SilentlyContinue'

function Set-RegDword([string]$Path, [string]$Name, [int]$Value) {
    if (-not (Test-Path $Path)) { New-Item -Path $Path -Force | Out-Null }
    Set-ItemProperty -Path $Path -Name $Name -Value $Value -Type DWord -Force | Out-Null
}

Write-Host "=== BAT DAU TOI UU HOA WINDOWS (AllTechnician) ==="
"#,
    );

    if opt.enable_network_sharing {
        s.push_str(
            r#"
Write-Host "[*] Bat chia se mang LAN & File/Printer Sharing..."
Enable-NetFirewallRule -Group '@FirewallAPI.dll,-32752' | Out-Null
Enable-NetFirewallRule -Group '@FirewallAPI.dll,-28502' | Out-Null
netsh advfirewall firewall set rule "group=Network Discovery" new enable=Yes | Out-Null
netsh advfirewall firewall set rule "group=File and Printer Sharing" new enable=Yes | Out-Null
Set-RegDword 'HKLM:\SYSTEM\CurrentControlSet\Control\Lsa' 'LimitBlankPasswordUse' 0
"#,
        );
    }

    if opt.show_this_pc_desktop {
        s.push_str(
            r#"
Write-Host "[*] Hien thi icon This PC tren Desktop..."
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel' '{20D04FE0-3AEA-1069-A2D8-08002B30309D}' 0
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\ClassicStartMenu' '{20D04FE0-3AEA-1069-A2D8-08002B30309D}' 0
"#,
        );
    }

    if opt.show_file_extensions {
        s.push_str(
            r#"
Write-Host "[*] Hien thi duoi mo rong file (.exe, .docx...)..."
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'HideFileExt' 0
"#,
        );
    }

    if opt.disable_cortana {
        s.push_str(
            r#"
Write-Host "[*] Tat Cortana..."
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' 'AllowCortana' 0
"#,
        );
    }

    if opt.disable_copilot_and_bing {
        s.push_str(
            r#"
Write-Host "[*] Tat Windows Copilot & Bing Search..."
Set-RegDword 'HKCU:\Software\Policies\Microsoft\Windows\WindowsCopilot' 'TurnOffWindowsCopilot' 1
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot' 'TurnOffWindowsCopilot' 1
Set-RegDword 'HKCU:\Software\Policies\Microsoft\Windows\Explorer' 'DisableSearchBoxSuggestions' 1
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' 'BingSearchEnabled' 0
"#,
        );
    }

    if opt.hide_meet_people_teams {
        s.push_str(
            r#"
Write-Host "[*] An Meet Now / People / Teams Chat tren Taskbar..."
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer' 'HideSCAMeetNow' 1
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\People' 'PeopleBand' 0
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'TaskbarMn' 0
"#,
        );
    }

    if opt.disable_start_suggestions {
        s.push_str(
            r#"
Write-Host "[*] Tat quang cao & goi y trong Start Menu..."
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'SubscribedContent-338388Enabled' 0
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'SystemPaneSuggestionsEnabled' 0
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'Start_IrisRecommendations' 0
"#,
        );
    }

    if opt.disable_uac {
        s.push_str(
            r#"
Write-Host "[*] Giam thong bao UAC (van giu EnableLUA=1 de chay duoc Store/UWP)..."
Set-RegDword 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' 'EnableLUA' 1
Set-RegDword 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' 'ConsentPromptBehaviorAdmin' 0
Set-RegDword 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' 'PromptOnSecureDesktop' 0
"#,
        );
    }

    if opt.skip_edge_first_run {
        s.push_str(
            r#"
Write-Host "[*] Bo qua man hinh chao mung lan dau cua Microsoft Edge..."
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' 'HideFirstRunExperience' 1
"#,
        );
    }

    if opt.disable_auto_windows_update {
        s.push_str(
            r#"
Write-Host "[*] Tat tu dong tai & ep cap nhat Windows Update..."
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU' 'NoAutoUpdate' 1
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU' 'AUOptions' 2
"#,
        );
    }

    if opt.disable_windows_defender {
        s.push_str(
            r#"
Write-Host "[*] Tat Windows Defender Real-Time Monitoring..."
Set-MpPreference -DisableRealtimeMonitoring $true
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows Defender' 'DisableAntiSpyware' 1
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows Defender\Real-Time Protection' 'DisableRealtimeMonitoring' 1
"#,
        );
    }

    if opt.disable_news_and_interests {
        s.push_str(
            r#"
Write-Host "[*] Tat News and Interests..."
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Feeds' 'EnableFeeds' 0
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Feeds' 'ShellFeedsTaskbarViewMode' 2
"#,
        );
    }

    if opt.disable_widgets {
        s.push_str(
            r#"
Write-Host "[*] Tat Widgets Win 11..."
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Dsh' 'AllowNewsAndInterests' 0
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'TaskbarDa' 0
"#,
        );
    }

    if opt.disable_notifications {
        s.push_str(
            r#"
Write-Host "[*] Tat thong bao Toast Notifications..."
Set-RegDword 'HKCU:\Software\Microsoft\Windows\CurrentVersion\PushNotifications' 'ToastEnabled' 0
"#,
        );
    }

    if opt.remove_one_drive {
        s.push_str(
            r#"
Write-Host "[*] Go bo OneDrive & chan tu dong chay lai..."
Stop-Process -Name OneDrive -Force
foreach ($od in @("$env:SystemRoot\SysWOW64\OneDriveSetup.exe", "$env:SystemRoot\System32\OneDriveSetup.exe", "$env:LOCALAPPDATA\Microsoft\OneDrive\OneDriveSetup.exe")) {
    if (Test-Path $od) { Start-Process -FilePath $od -ArgumentList '/uninstall' -Wait -WindowStyle Hidden }
}
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'OneDrive' -Force
Set-RegDword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OneDrive' 'DisableFileSyncNGSC' 1
Set-RegDword 'HKCU:\Software\Classes\CLSID\{018D5C66-4533-4307-9B53-224DE2ED1FE6}' 'System.IsPinnedToNameSpaceTree' 0
"#,
        );
    }

    if opt.disable_windows_spotlight {
        s.push_str(
            r#"
Write-Host "[*] Tat Windows Spotlight..."
Set-RegDword 'HKCU:\Software\Policies\Microsoft\Windows\CloudContent' 'DisableWindowsSpotlightFeatures' 1
"#,
        );
    }

    if opt.enable_dot_net35 {
        s.push_str(
            r#"
Write-Host "[*] Kiem tra & bat .NET Framework 3.5..."
$installed35 = (Get-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\NET Framework Setup\NDP\v3.5' -Name Install).Install
if ($installed35 -ne 1) {
    $sxsFound = $null
    $candidates = @('C:\Windows\Setup\Scripts\sxs')
    Get-PSDrive -PSProvider FileSystem | ForEach-Object {
        $candidates += (Join-Path $_.Root 'AutoWin_BFOS\sxs')
        $candidates += (Join-Path $_.Root 'sources\sxs')
    }
    foreach ($c in $candidates) {
        if ((Test-Path $c) -and (Get-ChildItem -Path $c -Filter '*netfx3*.cab')) { $sxsFound = $c; break }
    }
    if ($sxsFound) {
        dism.exe /Online /English /Enable-Feature /FeatureName:NetFx3 /All /LimitAccess /Source:"$sxsFound" /NoRestart /Quiet
    } else {
        dism.exe /Online /English /Enable-Feature /FeatureName:NetFx3 /All /NoRestart /Quiet
    }
}
"#,
        );
    }

    if opt.enable_legacy_components || opt.enable_smb1 {
        let mut features = Vec::new();
        if opt.enable_legacy_components {
            features.push("/FeatureName:LegacyComponents /FeatureName:DirectPlay");
        }
        if opt.enable_smb1 {
            features.push("/FeatureName:SMB1Protocol");
        }
        s.push_str(&format!(
            "\nWrite-Host \"[*] Bat tinh nang Windows ({})...\"\ndism.exe /Online /English /Enable-Feature {} /All /LimitAccess /NoRestart /Quiet\n",
            features.join(" "),
            features.join(" ")
        ));
    }

    s.push_str(
        r#"
Write-Host "=== HOAN TAT TOI UU HOA WINDOWS ==="
"#,
    );
    s
}
