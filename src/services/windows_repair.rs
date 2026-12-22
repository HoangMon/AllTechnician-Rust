//! 24 tác vụ Sửa Lỗi Hệ Thống Windows & Dọn App Rác (360, WPS, Opera, IFEO, SFC, DISM, Network, Store, USB Token...).

use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::services::process_runner;

pub struct RepairTaskMeta {
    pub key: &'static str,
    pub category: &'static str,
    pub category_en: &'static str,
    pub title: &'static str,
    pub title_en: &'static str,
    pub description: &'static str,
    pub description_en: &'static str,
}

pub const REPAIR_TASKS: &[RepairTaskMeta] = &[
    RepairTaskMeta { key: "network", category: "Mạng & Kết Nối", category_en: "Network & Connectivity", title: "🌐 Reset Mạng & DNS (Winsock/IP)", title_en: "🌐 Reset Network & DNS (Winsock/IP)", description: "Sửa lỗi mất mạng, chấm than vàng, rớt Wi-Fi/LAN.", description_en: "Fix no internet, yellow warning icon, Wi-Fi/LAN drops." },
    RepairTaskMeta { key: "reset_firewall", category: "Mạng & Kết Nối", category_en: "Network & Connectivity", title: "🛡 Reset Windows Firewall về mặc định", title_en: "🛡 Reset Windows Firewall to Default", description: "Khôi phục tường lửa Windows khi bị phần mềm chặn kết nối.", description_en: "Restore default Windows Firewall rules when apps block connections." },
    RepairTaskMeta { key: "reset_hosts", category: "Mạng & Kết Nối", category_en: "Network & Connectivity", title: "📄 Khôi phục file Hosts gốc", title_en: "📄 Restore Default Hosts File", description: "Sao lưu & đưa file hosts về mặc định, xóa chặn web/Adobe/MS.", description_en: "Back up and reset hosts file to default, removing blocked domains." },
    RepairTaskMeta { key: "clear_creds", category: "Mạng & Kết Nối", category_en: "Network & Connectivity", title: "🔑 Xóa Credential LAN lưu sai", title_en: "🔑 Clear Stale LAN Credentials", description: "Xóa mật khẩu mạng LAN/máy in cũ gây lỗi truy cập (giữ MS Account).", description_en: "Remove stale LAN/printer credentials (preserves Microsoft Account)." },
    RepairTaskMeta { key: "wu", category: "Hệ Thống & Update", category_en: "System & Windows Update", title: "🔄 Reset Bộ Đệm Windows Update", title_en: "🔄 Reset Windows Update Cache", description: "Sửa lỗi treo tải cập nhật, đổi tên SoftwareDistribution & catroot2.", description_en: "Fix stuck updates by resetting SoftwareDistribution & catroot2." },
    RepairTaskMeta { key: "sfc", category: "Hệ Thống & Update", category_en: "System & Windows Update", title: "🩺 Quét & Sửa File Hệ Thống (SFC)", title_en: "🩺 Scan & Repair System Files (SFC)", description: "Chạy sfc /scannow khôi phục DLL hệ thống bị lỗi.", description_en: "Run sfc /scannow to repair corrupted Windows system DLLs." },
    RepairTaskMeta { key: "dism", category: "Hệ Thống & Update", category_en: "System & Windows Update", title: "🛠 Sửa Ảnh Hệ Thống (DISM RestoreHealth)", title_en: "🛠 Repair System Image (DISM RestoreHealth)", description: "Chạy DISM /RestoreHealth khắc phục lỗi Component Store.", description_en: "Run DISM /RestoreHealth to repair Windows Component Store." },
    RepairTaskMeta { key: "fix_wmi", category: "Hệ Thống & Update", category_en: "System & Windows Update", title: "⚙ Sửa Kho WMI & Dịch Vụ Ổ Đĩa VDS", title_en: "⚙ Repair WMI Repository & VDS Service", description: "Khắc phục lỗi không đọc được phần cứng, phân vùng hoặc Disk Management.", description_en: "Fix hardware scanning, partition detection, and Disk Management errors." },
    RepairTaskMeta { key: "store", category: "Ứng Dụng & Giao Diện", category_en: "Apps & Shell UI", title: "🛒 Sửa Microsoft Store & Winget", title_en: "🛒 Repair Microsoft Store & Winget", description: "Đăng ký lại gói Appx Microsoft Store & App Installer.", description_en: "Re-register Microsoft Store & App Installer Appx packages." },
    RepairTaskMeta { key: "fix_snipping", category: "Ứng Dụng & Giao Diện", category_en: "Apps & Shell UI", title: "✂ Sửa Lỗi Snipping Tool", title_en: "✂ Repair Snipping Tool", description: "Đăng ký lại Microsoft.ScreenSketch khi bấm Win+Shift+S không chạy.", description_en: "Re-register Microsoft.ScreenSketch when Win+Shift+S fails." },
    RepairTaskMeta { key: "explorer", category: "Ứng Dụng & Giao Diện", category_en: "Apps & Shell UI", title: "🖥 Sửa Explorer, Taskbar & Icon Cache", title_en: "🖥 Reset Explorer, Taskbar & Icon Cache", description: "Xóa IconCache, khởi động lại Explorer & Windows Search.", description_en: "Clear IconCache and restart Windows Explorer & Search." },
    RepairTaskMeta { key: "audio", category: "Ứng Dụng & Giao Diện", category_en: "Apps & Shell UI", title: "🔊 Khởi Động Lại Dịch Vụ Âm Thanh", title_en: "🔊 Restart Windows Audio Services", description: "Sửa nhanh lỗi mất tiếng hoặc loa dấu X đỏ.", description_en: "Quickly fix missing audio or red X speaker icon." },
    RepairTaskMeta { key: "sync_time", category: "Văn Phòng & Kế Toán", category_en: "Office & Enterprise", title: "🕒 Đồng Bộ Múi Giờ VN (UTC+7)", title_en: "🕒 Sync Timezone (UTC+7) & Clock", description: "Đặt SE Asia Standard Time & ép đồng bộ đồng hồ chuẩn SSL.", description_en: "Set SE Asia Standard Time and force NTP clock resync for SSL." },
    RepairTaskMeta { key: "fix_token", category: "Văn Phòng & Kế Toán", category_en: "Office & Enterprise", title: "🔐 Sửa USB Token Chữ Ký Số & TLS 1.2", title_en: "🔐 Fix USB SmartCard Token & TLS 1.2", description: "Bật SmartCard (SCardSvr) & TLS 1.2 cho hóa đơn điện tử/thuế.", description_en: "Enable SmartCard services & SCHANNEL TLS 1.2 for digital signatures." },
    RepairTaskMeta { key: "enable_hyperv", category: "Văn Phòng & Kế Toán", category_en: "Office & Enterprise", title: "📦 Bật Ảo Hóa Hyper-V (Pro/Ent)", title_en: "📦 Enable Hyper-V Virtualization (Pro/Ent)", description: "Kiểm tra VT-x/AMD-V BIOS và kích hoạt Microsoft-Hyper-V.", description_en: "Check BIOS virtualization and enable Microsoft-Hyper-V." },
    RepairTaskMeta { key: "exit_testmode", category: "Văn Phòng & Kế Toán", category_en: "Office & Enterprise", title: "🚫 Tắt Chữ Test Mode Góc Màn Hình", title_en: "🚫 Disable Windows Test Mode Watermark", description: "Tắt testsigning & khôi phục integritychecks chuẩn.", description_en: "Disable testsigning and restore standard integrity checks." },
    RepairTaskMeta { key: "clean_360", category: "Gỡ Bloatware & Dọn Rác", category_en: "Debloat & Deep Cleanup", title: "🧹 Gỡ Sạch 360 Total Security", title_en: "🧹 Deep Remove 360 Total Security", description: "Diệt tiến trình, xóa service & toàn bộ thư mục 360Safe.", description_en: "Kill processes, delete services, and purge all 360Safe folders." },
    RepairTaskMeta { key: "clean_wps", category: "Gỡ Bloatware & Dọn Rác", category_en: "Debloat & Deep Cleanup", title: "🧹 Gỡ Sạch WPS Office & Khôi Phục Icon", title_en: "🧹 Deep Remove WPS Office & Restore Icons", description: "Gỡ Kingsoft/WPS và trả lại icon Word/Excel/PPT mặc định.", description_en: "Remove Kingsoft/WPS and restore default Word/Excel/PPT associations." },
    RepairTaskMeta { key: "clean_opera", category: "Gỡ Bloatware & Dọn Rác", category_en: "Debloat & Deep Cleanup", title: "🧹 Gỡ Sạch Opera / Opera GX Tự Cài", title_en: "🧹 Deep Remove Bundled Opera / Opera GX", description: "Xóa sạch tiến trình, lịch chạy ngầm và thư mục Opera.", description_en: "Remove Opera processes, scheduled tasks, and installation folders." },
    RepairTaskMeta { key: "block_bloat_ifeo", category: "Gỡ Bloatware & Dọn Rác", category_en: "Debloat & Deep Cleanup", title: "🛡 Chặn 360 / WPS / Opera Cài Lại (IFEO)", title_en: "🛡 Block 360 / WPS / Opera Reinstall (IFEO)", description: "Khóa Image File Execution Options ngăn app rác tự kích hoạt.", description_en: "Lock IFEO registry keys to prevent bundled bloatware from launching." },
    RepairTaskMeta { key: "cleanup", category: "Gỡ Bloatware & Dọn Rác", category_en: "Debloat & Deep Cleanup", title: "🗑 Dọn Temp, Prefetch & Thùng Rác", title_en: "🗑 Clean Temp, Prefetch & Recycle Bin", description: "Giải phóng nhanh file tạm hệ thống.", description_en: "Quickly purge temporary Windows files and Recycle Bin." },
    RepairTaskMeta { key: "clean_winsxs", category: "Gỡ Bloatware & Dọn Rác", category_en: "Debloat & Deep Cleanup", title: "📦 Dọn Kho WinSxS (DISM Cleanup)", title_en: "📦 Clean WinSxS Store (DISM Cleanup)", description: "Thu hồi hàng GB gói cập nhật Windows cũ an toàn.", description_en: "Safely reclaim gigabytes of superseded Windows Update components." },
    RepairTaskMeta { key: "clean_winold", category: "Gỡ Bloatware & Dọn Rác", category_en: "Debloat & Deep Cleanup", title: "🔥 Xóa Thư Mục C:\\Windows.old", title_en: "🔥 Delete C:\\Windows.old Folder", description: "Chiếm quyền & xóa sạch bản Windows cũ chiếm 15–30 GB.", description_en: "Take ownership and delete previous Windows installation (15–30 GB)." },
    RepairTaskMeta { key: "clear_eventlog", category: "Gỡ Bloatware & Dọn Rác", category_en: "Debloat & Deep Cleanup", title: "📋 Xóa Toàn Bộ Windows Event Logs", title_en: "📋 Clear All Windows Event Logs", description: "Làm sạch toàn bộ nhật ký sự kiện hệ thống (wevtutil).", description_en: "Clear all Windows Event Logs using wevtutil." },
];

pub async fn run_repair_task<F>(task_key: &str, mut log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    match task_key {
        "network" => {
            log("→ netsh winsock reset...".into());
            let r1 = process_runner::run_process("netsh.exe", &["winsock", "reset"], &mut log, Duration::from_secs(30)).await;
            log("→ netsh int ip reset...".into());
            let r2 = process_runner::run_process("netsh.exe", &["int", "ip", "reset"], &mut log, Duration::from_secs(30)).await;
            let _ = process_runner::run_process("ipconfig.exe", &["/flushdns"], &mut log, Duration::from_secs(15)).await;
            let _ = process_runner::run_process("ipconfig.exe", &["/registerdns"], &mut log, Duration::from_secs(20)).await;
            (r1.success() && r2.success(), "✓ Đã reset mạng Winsock, TCP/IP và DNS! Nên khởi động lại máy nếu vẫn mất mạng.".into())
        }
        "wu" => {
            let ps = r#"
foreach ($s in @('wuauserv','bits','cryptsvc','msiserver')) { Stop-Service -Name $s -Force -ErrorAction SilentlyContinue }
$ts = Get-Date -Format 'yyyyMMdd_HHmmss'
if (Test-Path 'C:\Windows\SoftwareDistribution') { Rename-Item 'C:\Windows\SoftwareDistribution' "SoftwareDistribution.bak_$ts" -ErrorAction SilentlyContinue }
if (Test-Path 'C:\Windows\System32\catroot2') { Rename-Item 'C:\Windows\System32\catroot2' "catroot2.bak_$ts" -ErrorAction SilentlyContinue }
foreach ($s in @('wuauserv','bits','cryptsvc','msiserver')) { Set-Service -Name $s -StartupType Manual -ErrorAction SilentlyContinue; Start-Service -Name $s -ErrorAction SilentlyContinue }
Write-Host 'Da khoi phuc bo dem Windows Update thanh cong!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(180)).await;
            (r.success(), if r.success() { "✓ Đã reset Windows Update thành công!".into() } else { format!("Lỗi: {}", r.stderr) })
        }
        "sfc" => {
            let r = process_runner::run_process("sfc.exe", &["/scannow"], log, Duration::from_secs(900)).await;
            (r.success(), if r.success() { "✓ Hoàn tất quét & sửa file hệ thống (SFC)!".into() } else { format!("SFC kết thúc với mã {}: {}", r.exit_code, r.stderr) })
        }
        "dism" => {
            let r = process_runner::run_process("DISM.exe", &["/Online", "/Cleanup-Image", "/RestoreHealth"], log, Duration::from_secs(1200)).await;
            (r.success(), if r.success() { "✓ DISM RestoreHealth hoàn tất!".into() } else { format!("DISM mã {}: {}", r.exit_code, r.stderr) })
        }
        "store" => {
            let ps = r#"
Get-AppxPackage -AllUsers *Microsoft.WindowsStore* | ForEach-Object { Add-AppxPackage -DisableDevelopmentMode -Register "$($_.InstallLocation)\AppXManifest.xml" -ErrorAction SilentlyContinue }
Get-AppxPackage -AllUsers *Microsoft.DesktopAppInstaller* | ForEach-Object { Add-AppxPackage -DisableDevelopmentMode -Register "$($_.InstallLocation)\AppXManifest.xml" -ErrorAction SilentlyContinue }
Write-Host 'Da dang ky lai Microsoft Store & Winget!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(120)).await;
            (r.success(), "✓ Đã đăng ký lại Microsoft Store & App Installer (Winget)!".into())
        }
        "audio" => {
            let _ = process_runner::run_process("net.exe", &["stop", "AudioEndpointBuilder", "/y"], &mut log, Duration::from_secs(20)).await;
            let _ = process_runner::run_process("net.exe", &["stop", "Audiosrv", "/y"], &mut log, Duration::from_secs(20)).await;
            let _ = process_runner::run_process("net.exe", &["start", "AudioEndpointBuilder"], &mut log, Duration::from_secs(20)).await;
            let r = process_runner::run_process("net.exe", &["start", "Audiosrv"], &mut log, Duration::from_secs(20)).await;
            (r.success(), "✓ Đã khởi động lại dịch vụ âm thanh Windows Audio!".into())
        }
        "cleanup" => {
            let ps = r#"
foreach ($p in @($env:TEMP, 'C:\Windows\Temp', 'C:\Windows\Prefetch')) {
    if (Test-Path $p) { Get-ChildItem -LiteralPath $p -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue }
}
Clear-RecycleBin -Force -ErrorAction SilentlyContinue
Write-Host 'Da don sach Temp, Prefetch va Thung rac!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(120)).await;
            (r.success(), "✓ Đã dọn sạch Temp, Prefetch và Thùng rác!".into())
        }
        "fix_wmi" => {
            let _ = process_runner::run_process("net.exe", &["stop", "winmgmt", "/y"], &mut log, Duration::from_secs(20)).await;
            let _ = process_runner::run_process("winmgmt.exe", &["/salvagerepository"], &mut log, Duration::from_secs(40)).await;
            let _ = process_runner::run_process("net.exe", &["start", "winmgmt"], &mut log, Duration::from_secs(20)).await;
            let _ = process_runner::run_process("sc.exe", &["config", "vds", "start=", "demand"], &mut log, Duration::from_secs(15)).await;
            let _ = process_runner::run_process("net.exe", &["start", "vds"], &mut log, Duration::from_secs(20)).await;
            (true, "✓ Đã sửa kho WMI và khởi chạy dịch vụ VDS!".into())
        }
        "explorer" => {
            let ps = r#"
Stop-Service -Name WSearch -Force -ErrorAction SilentlyContinue
Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1
Remove-Item "$env:LOCALAPPDATA\Microsoft\Windows\Explorer\iconcache*" -Force -ErrorAction SilentlyContinue
Start-Process explorer.exe
Start-Service -Name WSearch -ErrorAction SilentlyContinue
Write-Host 'Da reset Explorer & IconCache!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(45)).await;
            (r.success(), "✓ Đã khởi động lại Explorer & làm mới IconCache!".into())
        }
        "clean_360" => {
            let ps = r#"
Get-Process | Where-Object { $_.ProcessName -match '360|QHSafe|QHActive|ZhuDongFangYu' } | Stop-Process -Force -ErrorAction SilentlyContinue
Get-Service | Where-Object { $_.Name -match '360|QH|ZhuDong' } | ForEach-Object { Stop-Service $_.Name -Force -ErrorAction SilentlyContinue; sc.exe delete $_.Name | Out-Null }
foreach ($u in @('C:\Program Files (x86)\360\Total Security\Uninstall.exe','C:\Program Files\360\Total Security\Uninstall.exe')) {
    if (Test-Path $u) { Start-Process $u -ArgumentList '/S' -Wait -ErrorAction SilentlyContinue }
}
foreach ($d in @('C:\Program Files (x86)\360','C:\Program Files\360',"$env:APPDATA\360Safe","$env:LOCALAPPDATA\360","$env:ProgramData\360safe")) {
    if (Test-Path $d) { Remove-Item $d -Recurse -Force -ErrorAction SilentlyContinue }
}
Write-Host 'Da go sach 360 Total Security!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(120)).await;
            (r.success(), "✓ Đã gỡ sạch 360 Total Security!".into())
        }
        "clean_wps" => {
            let ps = r#"
Get-Process | Where-Object { $_.ProcessName -match 'wps|et|wpp|ksolaunch|wpscenter|wpscloudsvr' } | Stop-Process -Force -ErrorAction SilentlyContinue
Get-ScheduledTask | Where-Object { $_.TaskName -match 'WPS|Kingsoft' } | Unregister-ScheduledTask -Confirm:$false -ErrorAction SilentlyContinue
foreach ($d in @("$env:LOCALAPPDATA\Kingsoft","$env:APPDATA\kingsoft",'C:\Program Files (x86)\Kingsoft','C:\Program Files\Kingsoft')) {
    if (Test-Path $d) { Remove-Item $d -Recurse -Force -ErrorAction SilentlyContinue }
}
foreach ($k in @('HKCU:\Software\Kingsoft','HKLM:\SOFTWARE\Kingsoft','HKLM:\SOFTWARE\WOW6432Node\Kingsoft')) {
    Remove-Item $k -Recurse -Force -ErrorAction SilentlyContinue
}
cmd /c "assoc .docx=Word.Document.12 & assoc .doc=Word.Document.8 & assoc .xlsx=Excel.Sheet.12 & assoc .xls=Excel.Sheet.8 & assoc .pptx=PowerPoint.Show.12"
Write-Host 'Da go sach WPS Office va khoi phuc dinh dang MS Office!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(120)).await;
            (r.success(), "✓ Đã gỡ sạch WPS Office & khôi phục định dạng Word/Excel/PPT!".into())
        }
        "sync_time" => {
            let _ = process_runner::run_process("tzutil.exe", &["/s", "SE Asia Standard Time"], &mut log, Duration::from_secs(15)).await;
            let _ = process_runner::run_process("net.exe", &["start", "w32time"], &mut log, Duration::from_secs(15)).await;
            let _ = process_runner::run_process("w32tm.exe", &["/resync", "/force"], &mut log, Duration::from_secs(20)).await;
            (true, "✓ Đã đồng bộ múi giờ Việt Nam (UTC+7) và giờ chuẩn hệ thống!".into())
        }
        "fix_token" => {
            let ps = r#"
foreach ($s in @('SCardSvr','ScDeviceEnum','CryptSvc')) {
    Set-Service -Name $s -StartupType Automatic -ErrorAction SilentlyContinue
    Start-Service -Name $s -ErrorAction SilentlyContinue
}
$k = 'HKLM:\SYSTEM\CurrentControlSet\Control\SecurityProviders\SCHANNEL\Protocols\TLS 1.2\Client'
if (-not (Test-Path $k)) { New-Item $k -Force | Out-Null }
Set-ItemProperty -Path $k -Name Enabled -Value 1 -Type DWord -Force
Set-ItemProperty -Path $k -Name DisabledByDefault -Value 0 -Type DWord -Force
Write-Host 'Da bat dich vu USB Token SmartCard & TLS 1.2!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(30)).await;
            (r.success(), "✓ Đã kích hoạt SmartCard (USB Token) & chuẩn bảo mật TLS 1.2!".into())
        }
        "clean_opera" => {
            let ps = r#"
Get-Process | Where-Object { $_.ProcessName -match 'opera' } | Stop-Process -Force -ErrorAction SilentlyContinue
Get-ScheduledTask | Where-Object { $_.TaskName -match 'Opera' } | Unregister-ScheduledTask -Confirm:$false -ErrorAction SilentlyContinue
foreach ($d in @("$env:LOCALAPPDATA\Programs\Opera","$env:LOCALAPPDATA\Programs\Opera GX","$env:APPDATA\Opera Software","$env:LOCALAPPDATA\Opera Software",'C:\Program Files\Opera','C:\Program Files (x86)\Opera')) {
    if (Test-Path $d) { Remove-Item $d -Recurse -Force -ErrorAction SilentlyContinue }
}
Write-Host 'Da go sach Opera!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(120)).await;
            (r.success(), "✓ Đã gỡ sạch trình duyệt Opera / Opera GX!".into())
        }
        "reset_hosts" => {
            let hosts = Path::new(r"C:\Windows\System32\drivers\etc\hosts");
            let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
            let bak = format!(r"C:\Windows\System32\drivers\etc\hosts.bak_{}", ts);
            let _ = fs::copy(hosts, &bak);
            let default_hosts = "# Default Windows Hosts restored by AllTechnician\r\n127.0.0.1 localhost\r\n::1 localhost\r\n";
            match fs::write(hosts, default_hosts.as_bytes()) {
                Ok(()) => {
                    let _ = process_runner::run_process("ipconfig.exe", &["/flushdns"], &mut log, Duration::from_secs(15)).await;
                    (true, format!("✓ Đã khôi phục file hosts gốc (bản sao lưu tại {})!", bak))
                }
                Err(e) => (false, format!("Không ghi được file hosts (cần quyền Admin): {}", e)),
            }
        }
        "clear_creds" => {
            let ps = r#"
$lines = cmdkey /list | Select-String 'Target:'
foreach ($l in $lines) {
    $t = ($l.ToString() -replace '^.*Target:\s*','').Trim()
    if ($t -and $t -notmatch 'MicrosoftAccount|WindowsLive|SSO_POP') {
        cmdkey /delete:$t | Out-Null
        Write-Host "Da xoa: $t"
    }
}
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(30)).await;
            (r.success(), "✓ Đã xóa sạch Credential LAN cũ (vẫn giữ tài khoản Microsoft)!".into())
        }
        "fix_snipping" => {
            let ps = r#"
Get-AppxPackage -AllUsers *Microsoft.ScreenSketch* | ForEach-Object { Add-AppxPackage -DisableDevelopmentMode -Register "$($_.InstallLocation)\AppXManifest.xml" -ErrorAction SilentlyContinue }
Write-Host 'Da dang ky lai Snipping Tool!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(45)).await;
            (r.success(), "✓ Đã sửa lỗi Snipping Tool (Win + Shift + S)!".into())
        }
        "clean_winsxs" => {
            let r = process_runner::run_process("DISM.exe", &["/Online", "/Cleanup-Image", "/StartComponentCleanup"], log, Duration::from_secs(900)).await;
            (r.success(), if r.success() { "✓ Đã dọn gọn kho WinSxS thành công!".into() } else { format!("DISM mã {}: {}", r.exit_code, r.stderr) })
        }
        "clean_winold" => {
            if !Path::new(r"C:\Windows.old").exists() {
                return (true, "✓ Máy không có thư mục C:\\Windows.old!".into());
            }
            let _ = process_runner::run_process("takeown.exe", &["/F", r"C:\Windows.old", "/R", "/A", "/D", "Y"], &mut log, Duration::from_secs(180)).await;
            let _ = process_runner::run_process("icacls.exe", &[r"C:\Windows.old", "/grant", "Administrators:F", "/T", "/C", "/Q"], &mut log, Duration::from_secs(180)).await;
            let r = process_runner::run_process("cmd.exe", &["/c", "rmdir", "/S", "/Q", r"C:\Windows.old"], &mut log, Duration::from_secs(180)).await;
            (r.success(), "✓ Đã xóa sạch C:\\Windows.old!".into())
        }
        "exit_testmode" => {
            let _ = process_runner::run_process("bcdedit.exe", &["/set", "testsigning", "off"], &mut log, Duration::from_secs(15)).await;
            let _ = process_runner::run_process("bcdedit.exe", &["/set", "nointegritychecks", "off"], &mut log, Duration::from_secs(15)).await;
            (true, "✓ Đã tắt chế độ Test Mode! Khởi động lại máy để chữ mờ biến mất.".into())
        }
        "enable_hyperv" => {
            let check = process_runner::run_powershell(
                r#"$vt = (Get-CimInstance Win32_Processor | Select-Object -First 1).VirtualizationFirmwareEnabled; $hv = (Get-CimInstance Win32_ComputerSystem).HypervisorPresent; $ed = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').EditionID; Write-Output "$vt|$hv|$ed""#,
                |_| {},
                Duration::from_secs(15),
            )
            .await;
            let out = check.stdout.trim();
            if out.contains("Core") {
                return (false, "Windows Home (Core) không hỗ trợ Hyper-V chính thức. Cần Windows Pro/Enterprise.".into());
            }
            let r = process_runner::run_process(
                "DISM.exe",
                &["/Online", "/Enable-Feature", "/All", "/FeatureName:Microsoft-Hyper-V", "/NoRestart"],
                &mut log,
                Duration::from_secs(600),
            )
            .await;
            let _ = process_runner::run_process("bcdedit.exe", &["/set", "hypervisorlaunchtype", "auto"], &mut log, Duration::from_secs(15)).await;
            let ok = r.exit_code == 0 || r.exit_code == 3010;
            (ok, if ok { "✓ Đã bật Hyper-V! Khởi động lại máy để hoàn tất.".into() } else { format!("Lỗi bật Hyper-V: {}", r.stderr) })
        }
        "reset_firewall" => {
            let r = process_runner::run_process("netsh.exe", &["advfirewall", "reset"], log, Duration::from_secs(25)).await;
            (r.success(), "✓ Đã reset Windows Firewall về mặc định!".into())
        }
        "clear_eventlog" => {
            let r = process_runner::run_powershell(
                r#"wevtutil el | ForEach-Object { wevtutil cl "$_" 2>$null }; Write-Host 'Da xoa toan bo Event Logs!'"#,
                log,
                Duration::from_secs(60),
            )
            .await;
            (r.success(), "✓ Đã xóa sạch toàn bộ Windows Event Logs!".into())
        }
        "block_bloat_ifeo" => {
            let ps = r#"
$exes = @('360TotalSecurity.exe','QHSafeMain.exe','wps.exe','ksolaunch.exe','wpscenter.exe','opera_autoupdate.exe','launcher_opera.exe')
foreach ($e in $exes) {
    $k = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\$e"
    if (-not (Test-Path $k)) { New-Item $k -Force | Out-Null }
    Set-ItemProperty -Path $k -Name Debugger -Value 'systray.exe' -Type String -Force
}
Write-Host 'Da chan IFEO cho 360 / WPS / Opera!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(30)).await;
            (r.success(), "✓ Đã khóa IFEO chặn 360, WPS và Opera tự chạy ngầm!".into())
        }
        _ => (false, format!("Không nhận diện tác vụ: {}", task_key)),
    }
}
