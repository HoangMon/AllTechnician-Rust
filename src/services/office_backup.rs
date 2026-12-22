//! Cài đặt & bảo trì Microsoft Office (ODT chính chủ MS CDN) + Sao lưu/Phục hồi 8 thư mục người dùng + System Restore Point.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use walkdir::WalkDir;

use crate::services::process_runner;

#[derive(Debug, Clone)]
pub struct BackupFolderCandidate {
    pub key: String,
    pub label: String,
    pub path: PathBuf,
    pub size_text: String,
    pub is_selected: bool,
}

pub async fn install_office_odt<F>(
    product_id: &str,
    channel: &str,
    arch: &str,
    lang: &str,
    exclude_apps: &[String],
    add_project: bool,
    add_visio: bool,
    log: F,
) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let project_id = if product_id.contains("2024") {
        "ProjectPro2024Volume"
    } else if product_id.contains("2021") {
        "ProjectPro2021Volume"
    } else if product_id.contains("2019") {
        "ProjectPro2019Volume"
    } else {
        "ProjectProRetail"
    };
    let visio_id = if product_id.contains("2024") {
        "VisioPro2024Volume"
    } else if product_id.contains("2021") {
        "VisioPro2021Volume"
    } else if product_id.contains("2019") {
        "VisioPro2019Volume"
    } else {
        "VisioProRetail"
    };

    let mut excl_xml = String::new();
    for app in exclude_apps {
        excl_xml.push_str(&format!("      <ExcludeApp ID=\"{}\" />\r\n", app));
    }
    let proj_xml = if add_project {
        format!("    <Product ID=\"{}\"><Language ID=\"{}\" /></Product>\r\n", project_id, lang)
    } else {
        String::new()
    };
    let visio_xml = if add_visio {
        format!("    <Product ID=\"{}\"><Language ID=\"{}\" /></Product>\r\n", visio_id, lang)
    } else {
        String::new()
    };

    let xml = format!(
        r#"<Configuration>
  <Add OfficeClientEdition="{arch}" Channel="{channel}">
    <Product ID="{product_id}">
      <Language ID="{lang}" />
{excl_xml}    </Product>
{proj_xml}{visio_xml}  </Add>
  <Updates Enabled="TRUE" />
  <Display Level="Full" AcceptEULA="TRUE" />
  <Property Name="AUTOACTIVATE" Value="0" />
  <Property Name="FORCEAPPSHUTDOWN" Value="TRUE" />
</Configuration>"#
    );

    let tmp_dir = std::env::temp_dir().join(format!(
        "AllTech_Office_{}",
        chrono::Local::now().format("%H%M%S")
    ));
    if let Err(e) = fs::create_dir_all(&tmp_dir) {
        return (false, format!("Không tạo được thư mục tạm: {}", e));
    }
    let cfg_path = tmp_dir.join("configuration.xml");
    if let Err(e) = fs::write(&cfg_path, xml.as_bytes()) {
        return (false, format!("Không ghi được configuration.xml: {}", e));
    }

    let setup_path = tmp_dir.join("setup.exe");
    let ps = format!(
        r#"
$ErrorActionPreference = 'Stop'
Write-Host "Dang tai Microsoft Office Deployment Tool (setup.exe)..."
& curl.exe -fsSL --max-time 180 -o '{setup}' "https://officecdn.microsoft.com/pr/wsus/setup.exe"
Write-Host "Dang khoi chay trinh cai dat Microsoft Office (tu MS CDN)..."
$p = Start-Process -FilePath '{setup}' -ArgumentList '/configure "{cfg}"' -Wait -PassThru
exit $p.ExitCode
"#,
        setup = setup_path.to_string_lossy().replace('\'', "''"),
        cfg = cfg_path.to_string_lossy().replace('\'', "''"),
    );

    let r = process_runner::run_powershell(&ps, log, Duration::from_secs(2700)).await;
    let ok = r.exit_code == 0 || r.exit_code == 3010;
    (ok, if ok { "✓ Đã cài đặt Microsoft Office hoàn tất!".into() } else { format!("ODT kết thúc với mã {}: {}", r.exit_code, r.stderr) })
}

pub async fn run_office_maintenance<F>(task_key: &str, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    match task_key {
        "quick_repair" => {
            let exe = r"C:\Program Files\Common Files\Microsoft Shared\ClickToRun\OfficeClickToRun.exe";
            if !Path::new(exe).exists() {
                return (false, "Không tìm thấy OfficeClickToRun.exe (chưa cài Office Click-to-Run).".into());
            }
            let r = process_runner::run_process(
                exe,
                &["scenario=Repair", "platform=x64", "culture=en-us", "RepairType=QuickRepair", "DisplayLevel=True"],
                log,
                Duration::from_secs(900),
            )
            .await;
            (r.success(), "✓ Đã chạy sửa lỗi nhanh Microsoft Office (QuickRepair)!".into())
        }
        "fix_icons" => {
            let ps = r#"
cmd /c "assoc .docx=Word.Document.12 & assoc .doc=Word.Document.8 & assoc .xlsx=Excel.Sheet.12 & assoc .xls=Excel.Sheet.8 & assoc .pptx=PowerPoint.Show.12 & assoc .ppt=PowerPoint.Show.8"
Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
Start-Process explorer.exe
Write-Host 'Da sua lien ket icon Word/Excel/PowerPoint!'
"#;
            let r = process_runner::run_powershell(ps, log, Duration::from_secs(30)).await;
            (r.success(), "✓ Đã khôi phục liên kết file & icon Word / Excel / PowerPoint!".into())
        }
        "uninstall_all" => {
            let tmp = std::env::temp_dir().join("AllTech_OfficeRemove");
            let _ = fs::create_dir_all(&tmp);
            let xml = r#"<Configuration><Remove All="TRUE" /><Display Level="Full" AcceptEULA="TRUE" /><Property Name="FORCEAPPSHUTDOWN" Value="TRUE" /></Configuration>"#;
            let cfg = tmp.join("remove.xml");
            let _ = fs::write(&cfg, xml.as_bytes());
            let setup = tmp.join("setup.exe");
            let ps = format!(
                r#"& curl.exe -fsSL --max-time 180 -o '{s}' "https://officecdn.microsoft.com/pr/wsus/setup.exe"; $p = Start-Process '{s}' -ArgumentList '/configure "{c}"' -Wait -PassThru; exit $p.ExitCode"#,
                s = setup.to_string_lossy().replace('\'', "''"),
                c = cfg.to_string_lossy().replace('\'', "''"),
            );
            let r = process_runner::run_powershell(&ps, log, Duration::from_secs(1200)).await;
            (r.success(), if r.success() { "✓ Đã gỡ sạch toàn bộ Microsoft Office!".into() } else { format!("Lỗi gỡ Office: {}", r.stderr) })
        }
        "clean_license" => crate::services::license_cleaner::clean_kms_and_crack_traces(log).await,
        _ => (false, "Tác vụ Office không hợp lệ.".into()),
    }
}

fn estimate_size_bounded(path: &Path, max_files: usize) -> u64 {
    if path.is_file() {
        return fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    let mut sum = 0u64;
    let mut count = 0usize;
    for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(m) = entry.metadata() {
                sum += m.len();
            }
            count += 1;
            if count >= max_files {
                break;
            }
        }
    }
    sum
}

fn fmt_size(bytes: u64) -> String {
    if bytes >= 1_073_741_824 {
        format!("{:.2} GB", bytes as f64 / 1_073_741_824.0)
    } else {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    }
}

/// Trả về danh sách 8 thư mục sao lưu tức thì (< 1ms, không WalkDir) để không làm chậm khởi động app.
pub fn get_backup_folder_candidates_fast() -> Vec<BackupFolderCandidate> {
    let mut list = Vec::new();
    let docs = dirs::document_dir().unwrap_or_else(|| PathBuf::from(r"C:\Users\Public\Documents"));
    let local_app = dirs::data_local_dir().unwrap_or_default();

    let defs: Vec<(&str, &str, Option<PathBuf>, bool)> = vec![
        ("Desktop", "🖥 Desktop (Màn hình nền)", dirs::desktop_dir(), true),
        ("Documents", "📄 Documents (Tài liệu)", Some(docs.clone()), true),
        ("Downloads", "⬇ Downloads (Tải xuống)", dirs::download_dir(), true),
        ("Pictures", "🖼 Pictures (Hình ảnh)", dirs::picture_dir(), false),
        ("Videos", "🎬 Videos (Phim/Clip)", dirs::video_dir(), false),
        ("Music", "🎵 Music (Nhạc)", dirs::audio_dir(), false),
        ("Zalo", "💬 Zalo Received Files", Some(docs.join("Zalo Received Files")), true),
        (
            "Bookmarks",
            "🔖 Bookmarks Chrome / Edge",
            Some(local_app.join(r"Google\Chrome\User Data\Default\Bookmarks")),
            true,
        ),
    ];

    for (key, label, path_opt, selected) in defs {
        if let Some(p) = path_opt {
            let sz = if p.exists() {
                "...".to_string()
            } else {
                "Không có dữ liệu".to_string()
            };
            list.push(BackupFolderCandidate {
                key: key.to_string(),
                label: label.to_string(),
                path: p,
                size_text: sz,
                is_selected: selected,
            });
        }
    }
    list
}

pub fn get_backup_folder_candidates() -> Vec<BackupFolderCandidate> {
    let mut list = Vec::new();
    let docs = dirs::document_dir().unwrap_or_else(|| PathBuf::from(r"C:\Users\Public\Documents"));
    let local_app = dirs::data_local_dir().unwrap_or_default();

    let defs: Vec<(&str, &str, Option<PathBuf>, bool)> = vec![
        ("Desktop", "🖥 Desktop (Màn hình nền)", dirs::desktop_dir(), true),
        ("Documents", "📄 Documents (Tài liệu)", Some(docs.clone()), true),
        ("Downloads", "⬇ Downloads (Tải xuống)", dirs::download_dir(), true),
        ("Pictures", "🖼 Pictures (Hình ảnh)", dirs::picture_dir(), false),
        ("Videos", "🎬 Videos (Phim/Clip)", dirs::video_dir(), false),
        ("Music", "🎵 Music (Nhạc)", dirs::audio_dir(), false),
        ("Zalo", "💬 Zalo Received Files", Some(docs.join("Zalo Received Files")), true),
        (
            "Bookmarks",
            "🔖 Bookmarks Chrome / Edge",
            Some(local_app.join(r"Google\Chrome\User Data\Default\Bookmarks")),
            true,
        ),
    ];

    for (key, label, path_opt, selected) in defs {
        if let Some(p) = path_opt {
            let sz = if p.exists() {
                fmt_size(estimate_size_bounded(&p, 2500))
            } else {
                "Không có dữ liệu".to_string()
            };
            list.push(BackupFolderCandidate {
                key: key.to_string(),
                label: label.to_string(),
                path: p,
                size_text: sz,
                is_selected: selected,
            });
        }
    }
    list
}

pub async fn backup_user_folders<F>(
    selected: &[(String, PathBuf)],
    dest_root: &Path,
    mut log: F,
) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let backup_dir = dest_root.join(format!("AllTech_Backup_{}", ts));
    if let Err(e) = fs::create_dir_all(&backup_dir) {
        return (false, format!("Không tạo được thư mục sao lưu: {}", e));
    }

    for (key, src) in selected {
        if !src.exists() {
            log(format!("↷ Bỏ qua {} (không tồn tại)", key));
            continue;
        }
        let target = backup_dir.join(key);
        let _ = fs::create_dir_all(&target);
        if key == "Bookmarks" {
            let _ = fs::copy(src, target.join("Chrome_Bookmarks"));
            if let Some(local_app) = dirs::data_local_dir() {
                let edge_bm = local_app.join(r"Microsoft\Edge\User Data\Default\Bookmarks");
                if edge_bm.exists() {
                    let _ = fs::copy(edge_bm, target.join("Edge_Bookmarks"));
                }
            }
            log("✓ Đã sao lưu Bookmarks Chrome & Edge.".into());
            continue;
        }
        log(format!("→ Đang sao lưu {} ({})...", key, src.display()));
        let src_s = src.to_string_lossy().to_string();
        let dst_s = target.to_string_lossy().to_string();
        let mut args = vec![src_s.as_str(), dst_s.as_str(), "/E", "/MT:8", "/R:1", "/W:1", "/NP", "/NFL", "/NDL", "/XJ"];
        if key == "Documents" {
            args.push("/XD");
            args.push("Zalo Received Files");
        }
        let _ = process_runner::run_process("robocopy.exe", &args, &mut log, Duration::from_secs(1800)).await;
    }
    (true, format!("✓ Hoàn tất sao lưu dữ liệu khách tại:\n{}", backup_dir.display()))
}

pub async fn restore_user_folders<F>(backup_root: &Path, mut log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    if !backup_root.exists() {
        return (false, "Thư mục bản sao lưu không tồn tại.".into());
    }
    let docs = dirs::document_dir().unwrap_or_else(|| PathBuf::from(r"C:\Users\Public\Documents"));
    let mapping: Vec<(&str, Option<PathBuf>)> = vec![
        ("Desktop", dirs::desktop_dir()),
        ("Documents", Some(docs.clone())),
        ("Downloads", dirs::download_dir()),
        ("Pictures", dirs::picture_dir()),
        ("Videos", dirs::video_dir()),
        ("Music", dirs::audio_dir()),
        ("Zalo", Some(docs.join("Zalo Received Files"))),
    ];

    for (key, dest_opt) in mapping {
        let src = backup_root.join(key);
        if src.exists() {
            if let Some(dest) = dest_opt {
                log(format!("→ Đang phục hồi {} về {}...", key, dest.display()));
                let s = src.to_string_lossy().to_string();
                let d = dest.to_string_lossy().to_string();
                let _ = process_runner::run_process("robocopy.exe", &[&s, &d, "/E", "/MT:8", "/R:1", "/W:1", "/NP", "/NFL", "/NDL"], &mut log, Duration::from_secs(1800)).await;
            }
        }
    }
    let bm_src = backup_root.join("Bookmarks").join("Chrome_Bookmarks");
    if bm_src.exists() {
        if let Some(local_app) = dirs::data_local_dir() {
            let dest = local_app.join(r"Google\Chrome\User Data\Default");
            let _ = fs::create_dir_all(&dest);
            let _ = fs::copy(bm_src, dest.join("Bookmarks"));
            log("✓ Đã phục hồi Chrome Bookmarks.".into());
        }
    }
    (true, "✓ Hoàn tất phục hồi dữ liệu người dùng!".into())
}

pub async fn create_system_restore_point<F>(description: &str, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let desc = if description.trim().is_empty() {
        "AllTechnician Safe Backup Point"
    } else {
        description.trim()
    }
    .replace('\'', "''");

    let ps = format!(
        r#"
foreach ($s in @('winmgmt','vss','swprv')) {{
    Set-Service -Name $s -StartupType Manual -ErrorAction SilentlyContinue
    Start-Service -Name $s -ErrorAction SilentlyContinue
}}
Enable-ComputerRestore -Drive "$env:SystemDrive\" -ErrorAction SilentlyContinue
$k = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore'
if (-not (Test-Path $k)) {{ New-Item $k -Force | Out-Null }}
Set-ItemProperty -Path $k -Name SystemRestorePointCreationFrequency -Value 0 -Type DWord -Force
try {{
    Checkpoint-Computer -Description '{desc}' -RestorePointType 'MODIFY_SETTINGS' -ErrorAction Stop
    Write-Host 'Da tao System Restore Point thanh cong!'
}} catch {{
    Invoke-CimMethod -Namespace 'root\default' -ClassName 'SystemRestore' -MethodName 'CreateRestorePoint' -Arguments @{{ Description = '{desc}'; RestorePointType = [uint32]12; EventType = [uint32]100 }} | Out-Null
    Write-Host 'Da tao System Restore Point (CIM)!'
}}
"#
    );
    let r = process_runner::run_powershell(&ps, log, Duration::from_secs(90)).await;
    (r.success(), if r.success() { format!("✓ Đã tạo điểm khôi phục hệ thống '{}'!", description) } else { format!("Lỗi tạo Restore Point: {}", r.stderr) })
}
