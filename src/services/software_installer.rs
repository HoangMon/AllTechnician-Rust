//! Phát hiện phần mềm đã cài (đọc trực tiếp Win32 Registry siêu nhanh)
//! và sinh script cài đặt tự động (`AutoWin_InstallSoftwares.ps1`) + tải bộ cài offline.

use std::fs;
use std::path::PathBuf;

use crate::models::SoftwareItem;
use crate::services::win32_native;

/// Quét siêu nhanh các phần mềm đã cài trên máy bằng Win32 Registry + thư mục Portable.
pub fn refresh_installed_state(items: &mut [SoftwareItem]) {
    let mut haystack: Vec<String> = win32_native::collect_installed_display_names()
        .into_iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();

    let extra_dirs = [
        PathBuf::from(r"C:\Program Files\AllTechPortable"),
        PathBuf::from(r"C:\Program Files\MonbeoPortable"),
        PathBuf::from(r"C:\Program Files\AutoWinPortable"),
    ];
    for dir in &extra_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for e in entries.flatten() {
                if let Some(name) = e.file_name().to_str() {
                    haystack.push(name.to_ascii_lowercase());
                }
            }
        }
    }
    if let Some(desktop) = dirs::desktop_dir() {
        if let Ok(entries) = fs::read_dir(desktop) {
            for e in entries.flatten() {
                if let Some(name) = e.file_name().to_str() {
                    haystack.push(name.to_ascii_lowercase());
                }
            }
        }
    }

    for item in items.iter_mut() {
        let keywords: Vec<String> = if !item.detect_keywords.is_empty() {
            item.detect_keywords
                .iter()
                .map(|k| k.trim().to_ascii_lowercase())
                .filter(|k| !k.is_empty())
                .collect()
        } else {
            let base = item
                .name
                .split('(')
                .next()
                .unwrap_or(&item.name)
                .trim()
                .to_ascii_lowercase();
            if base.is_empty() { Vec::new() } else { vec![base] }
        };

        item.is_installed = keywords
            .iter()
            .any(|kw| haystack.iter().any(|h| h.contains(kw)));
    }
}

fn ps_escape(s: &str) -> String {
    s.replace('\'', "''")
}

/// Sinh script cài đặt phần mềm tự động (Winget + Direct URL + GitHub/Scoop/Winget-Manifest + Office ODT/IMG).
pub fn build_auto_install_script(items: &[SoftwareItem], max_wait_sec: i32) -> String {
    let mut selected: Vec<&SoftwareItem> = items.iter().filter(|i| i.is_selected).collect();
    // Đẩy Telegram xuống cuối để tránh updater chen ngang các bộ cài khác
    selected.sort_by_key(|i| {
        if i.id.to_ascii_lowercase().contains("telegram")
            || i.name.to_ascii_lowercase().contains("telegram")
        {
            1
        } else {
            0
        }
    });

    let wait_sec = max_wait_sec.max(10);
    let mut s = format!(
        r#"# AllTechnician (Rust) — Auto Software Installer Script
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$ProgressPreference = 'SilentlyContinue'
$ErrorActionPreference = 'Continue'

$SuccessApps = New-Object System.Collections.Generic.List[string]
$FailedApps  = New-Object System.Collections.Generic.List[string]

function Write-Log([string]$msg) {{
    $line = "[$(Get-Date -Format 'HH:mm:ss')] $msg"
    Write-Host $line
}}

function Test-InternetReady {{
    try {{
        $req = [System.Net.WebRequest]::Create('http://www.msftconnecttest.com/connecttest.txt')
        $req.Timeout = 4000
        $resp = $req.GetResponse(); $resp.Close(); return $true
    }} catch {{}}
    try {{
        $tcp = New-Object System.Net.Sockets.TcpClient
        $ar = $tcp.BeginConnect('1.1.1.1', 443, $null, $null)
        if ($ar.AsyncWaitHandle.WaitOne(2000, $false) -and $tcp.Connected) {{ $tcp.Close(); return $true }}
        $tcp.Close()
    }} catch {{}}
    return (Test-Connection -ComputerName '1.1.1.1' -Count 1 -Quiet -ErrorAction SilentlyContinue)
}}

Write-Log "Dang kiem tra ket noi mang (toi da {wait_sec}s)..."
$waited = 0
while (-not (Test-InternetReady) -and $waited -lt {wait_sec}) {{
    Start-Sleep -Seconds 3; $waited += 3
}}
if (-not (Test-InternetReady)) {{
    Write-Log "[LOI] Khong co ket noi Internet sau {wait_sec}s!"
    exit 1
}}

$WingetExe = $null
$wgCmd = Get-Command winget.exe -ErrorAction SilentlyContinue
if ($wgCmd) {{ $WingetExe = $wgCmd.Source }}
elseif (Test-Path "$env:LOCALAPPDATA\Microsoft\WindowsApps\winget.exe") {{
    $WingetExe = "$env:LOCALAPPDATA\Microsoft\WindowsApps\winget.exe"
}}
$WingetReady = $false
if ($WingetExe) {{
    try {{
        $ver = & $WingetExe --version 2>$null
        if (-not [string]::IsNullOrWhiteSpace(($ver -join ''))) {{ $WingetReady = $true }}
    }} catch {{}}
}}

function Resolve-DynamicUrl([string]$Url) {{
    if ($Url -like 'github-latest://*') {{
        $rest = $Url.Substring(16); $p = $rest -split '\|', 2
        $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$($p[0])/releases/latest" -Headers @{{'User-Agent'='AllTechnician'}} -TimeoutSec 20
        $asset = $rel.assets | Where-Object {{ $_.name -match $p[1] }} | Select-Object -First 1
        if ($asset) {{ return $asset.browser_download_url }}
    }}
    if ($Url -like 'scoop://*') {{
        $rest = $Url.Substring(8); $p = $rest -split '/', 2
        $j = Invoke-RestMethod -Uri "https://raw.githubusercontent.com/ScoopInstaller/$($p[0])/master/bucket/$($p[1]).json" -TimeoutSec 20
        $u = if ($j.architecture.'64bit'.url) {{ $j.architecture.'64bit'.url }} else {{ $j.url }}
        if ($u -is [array]) {{ $u = $u[0] }}
        return ($u -replace '#/.*$','')
    }}
    return $Url
}}

function Install-DirectInstaller([string]$Name, [string]$Url, [string]$SilentArgs, [bool]$IsZip, [string]$PortableExe) {{
    try {{
        $resolved = Resolve-DynamicUrl $Url
        $tmpDir = Join-Path $env:TEMP "AllTech_App_$(Get-Random)"
        New-Item -ItemType Directory -Path $tmpDir -Force | Out-Null
        $ext = if ($IsZip) {{ '.zip' }} elseif ($resolved -match '\.msi(\?|$)') {{ '.msi' }} else {{ '.exe' }}
        $outFile = Join-Path $tmpDir ("setup" + $ext)
        Write-Log "Dang tai $Name..."
        & curl.exe -fsSL --connect-timeout 15 --max-time 300 -A "Mozilla/5.0 Chrome/131.0" -o $outFile $resolved
        if (-not (Test-Path $outFile) -or (Get-Item $outFile).Length -lt 10240) {{
            Invoke-WebRequest -Uri $resolved -OutFile $outFile -UseBasicParsing -TimeoutSec 180
        }}
        $bytes = [System.IO.File]::ReadAllBytes($outFile)
        if ($bytes.Length -lt 10240) {{ throw "File tai ve qua nho hoac loi HTML." }}
        if ($bytes[0] -eq 0x50 -and $bytes[1] -eq 0x4B) {{ $IsZip = $true }}
        elseif ($bytes[0] -eq 0xD0 -and $bytes[1] -eq 0xCF) {{
            $msi = Join-Path $tmpDir "setup.msi"; Rename-Item $outFile $msi -Force; $outFile = $msi
        }}
        if ($IsZip) {{
            $safe = ($Name -replace '[^a-zA-Z0-9_\-]','')
            $dest = "C:\Program Files\AllTechPortable\$safe"
            New-Item -ItemType Directory -Path $dest -Force | Out-Null
            Expand-Archive -Path $outFile -DestinationPath $dest -Force
            if ($PortableExe) {{
                $exeFound = Get-ChildItem -Path $dest -Filter $PortableExe -Recurse | Select-Object -First 1
                if ($exeFound) {{
                    $ws = New-Object -ComObject WScript.Shell
                    $sc = $ws.CreateShortcut("$([Environment]::GetFolderPath('Desktop'))\$Name.lnk")
                    $sc.TargetPath = $exeFound.FullName; $sc.WorkingDirectory = $exeFound.DirectoryName; $sc.Save()
                }}
            }}
            $SuccessApps.Add($Name); Write-Log "[OK] Da cai Portable: $Name"; return
        }}
        if ($SilentArgs -eq '__PORTABLE_EXE__') {{
            $safe = ($Name -replace '[^a-zA-Z0-9_\-]','')
            $dest = "C:\Program Files\AllTechPortable\$safe"
            New-Item -ItemType Directory -Path $dest -Force | Out-Null
            $targetExe = Join-Path $dest "$safe.exe"
            Copy-Item $outFile $targetExe -Force
            $ws = New-Object -ComObject WScript.Shell
            $sc = $ws.CreateShortcut("$([Environment]::GetFolderPath('Desktop'))\$Name.lnk")
            $sc.TargetPath = $targetExe; $sc.Save()
            $SuccessApps.Add($Name); Write-Log "[OK] Da cai Portable EXE: $Name"; return
        }}
        Write-Log "Dang cai dat im lang $Name..."
        if ($outFile.EndsWith('.msi')) {{
            $p = Start-Process msiexec.exe -ArgumentList "/i `"$outFile`" /qn /norestart" -Wait -PassThru
        }} else {{
            $p = Start-Process -FilePath $outFile -ArgumentList $SilentArgs -Wait -PassThru
        }}
        if ($p.ExitCode -eq 0 -or $p.ExitCode -eq 3010) {{
            $SuccessApps.Add($Name); Write-Log "[OK] Hoan tat: $Name"
        }} else {{
            $FailedApps.Add($Name); Write-Log "[CANH BAO] $Name tra ve ma $($p.ExitCode)"
        }}
    }} catch {{
        $FailedApps.Add($Name); Write-Log "[LOI] Khong cai duoc $Name : $($_.Exception.Message)"
    }}
}}

function Install-OfficeOdt([string]$Name, [string]$ProductId, [string]$Channel, [string]$Excludes) {{
    try {{
        $tmp = Join-Path $env:TEMP "AllTech_ODT_$(Get-Random)"
        New-Item -ItemType Directory -Path $tmp -Force | Out-Null
        $setup = Join-Path $tmp "setup.exe"
        Write-Log "Dang tai Microsoft ODT setup.exe cho $Name..."
        & curl.exe -fsSL --max-time 180 -o $setup "https://officecdn.microsoft.com/pr/wsus/setup.exe"
        $exclXml = ""
        foreach ($e in ($Excludes -split ',')) {{
            if (-not [string]::IsNullOrWhiteSpace($e)) {{ $exclXml += "      <ExcludeApp ID=`"$($e.Trim())`" />`r`n" }}
        }}
        $xml = @"
<Configuration>
  <Remove All="TRUE" />
  <RemoveMSI />
  <Add OfficeClientEdition="64" Channel="$Channel" AllowCdnFallback="TRUE">
    <Product ID="$ProductId">
      <Language ID="en-us" />
$exclXml    </Product>
  </Add>
  <Updates Enabled="FALSE" />
  <Display Level="None" AcceptEULA="TRUE" />
  <Property Name="AUTOACTIVATE" Value="0" />
</Configuration>
"@
        $cfg = Join-Path $tmp "configuration.xml"
        [System.IO.File]::WriteAllText($cfg, $xml, [System.Text.Encoding]::UTF8)
        Write-Log "Dang cai dat $Name qua Microsoft CDN (mat 5-15 phut)..."
        $p = Start-Process -FilePath $setup -ArgumentList "/configure `"$cfg`"" -Wait -PassThru
        if ($p.ExitCode -eq 0 -or $p.ExitCode -eq 3010) {{
            $SuccessApps.Add($Name); Write-Log "[OK] Da cai xong $Name"
        }} else {{
            $FailedApps.Add($Name); Write-Log "[LOI] Office ODT tra ve ma $($p.ExitCode)"
        }}
    }} catch {{
        $FailedApps.Add($Name); Write-Log "[LOI] Office ODT: $($_.Exception.Message)"
    }}
}}
"#
    );

    for app in &selected {
        let name = ps_escape(&app.name);
        let method = app.install_method.to_ascii_lowercase();
        if method == "office-odt" || method == "office-img" {
            s.push_str(&format!(
                "\nInstall-OfficeOdt -Name '{}' -ProductId '{}' -Channel '{}' -Excludes '{}'\n",
                name,
                ps_escape(&app.winget_id),
                ps_escape(if method == "office-img" { "Current" } else { &app.direct_url }),
                ps_escape(&app.silent_args),
            ));
        } else if method == "winget" && !app.winget_id.trim().is_empty() {
            s.push_str(&format!(
                r#"
Write-Log "Dang cai dat {name}..."
if ($WingetReady) {{
    & $WingetExe install --id '{wid}' -e --silent --accept-package-agreements --accept-source-agreements --disable-interactivity
    if ($LASTEXITCODE -eq 0 -or $LASTEXITCODE -eq -1978335189) {{
        $SuccessApps.Add('{name}'); Write-Log "[OK] Winget xong: {name}"
    }} else {{
        Install-DirectInstaller -Name '{name}' -Url '{url}' -SilentArgs '{args}' -IsZip ${is_zip} -PortableExe '{pexe}'
    }}
}} else {{
    Install-DirectInstaller -Name '{name}' -Url '{url}' -SilentArgs '{args}' -IsZip ${is_zip} -PortableExe '{pexe}'
}}
"#,
                name = name,
                wid = ps_escape(&app.winget_id),
                url = ps_escape(&app.direct_url),
                args = ps_escape(&app.silent_args),
                is_zip = if app.is_zip_portable { "true" } else { "false" },
                pexe = ps_escape(&app.portable_exe_name),
            ));
        } else {
            s.push_str(&format!(
                "\nInstall-DirectInstaller -Name '{}' -Url '{}' -SilentArgs '{}' -IsZip ${} -PortableExe '{}'\n",
                name,
                ps_escape(&app.direct_url),
                ps_escape(&app.silent_args),
                if app.is_zip_portable { "true" } else { "false" },
                ps_escape(&app.portable_exe_name),
            ));
        }
    }

    s.push_str(
        r#"
Write-Log "=== TONG KET: Thanh cong $($SuccessApps.Count) | That bai $($FailedApps.Count) ==="
if ($FailedApps.Count -eq 0) { exit 0 } else { exit 2 }
"#,
    );
    s
}

/// Sinh script chỉ tải bộ cài phần mềm về thư mục offline (không cài đặt).
pub fn build_download_only_script(items: &[SoftwareItem], target_folder: &str) -> String {
    let selected: Vec<&SoftwareItem> = items.iter().filter(|i| i.is_selected).collect();
    let mut s = format!(
        r#"# AllTechnician (Rust) — Offline Software Downloader
$Target = '{}'
New-Item -ItemType Directory -Path $Target -Force | Out-Null
Write-Host "Dang tai {} phan mem ve $Target..."
"#,
        ps_escape(target_folder),
        selected.len()
    );
    for app in selected {
        if !app.direct_url.trim().is_empty() && app.direct_url.starts_with("http") {
            let safe_name: String = app
                .id
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            let ext = if app.is_zip_portable {
                "zip"
            } else if app.direct_url.to_ascii_lowercase().contains(".msi") {
                "msi"
            } else {
                "exe"
            };
            s.push_str(&format!(
                "Write-Host '-> Tai {}...'\n& curl.exe -fsSL -L -o \"$Target\\{}.{}\" '{}'\n",
                ps_escape(&app.name),
                safe_name,
                ext,
                ps_escape(&app.direct_url)
            ));
        }
    }
    s.push_str("Write-Host 'Hoan tat tai xuong!'\n");
    s
}
