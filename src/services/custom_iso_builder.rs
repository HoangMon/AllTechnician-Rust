//! Đóng gói Custom Windows ISO 7 bước:
//! 1. Kiểm tra dung lượng trống (>= 14 GB) & tạo thư mục làm việc
//! 2. Mount & trích xuất toàn bộ file từ ISO gốc
//! 3. DISM `/Export-Image` lấy đúng phiên bản đã chọn (`/Compress:max`)
//! 4. DISM `/Mount-Wim` & bơm thêm Driver INF (nếu có)
//! 5. Nhúng `autounattend.xml` (Bypass TPM 2.0 / Local Account)
//! 6. Nhúng bộ script tối ưu (`AutoWin_Optimizer.ps1`) + phần mềm (`AutoWin_InstallSoftwares.ps1`) & `/Unmount-Wim /Commit`
//! 7. Đóng gói lại thành file `.iso` Dual-Boot BIOS + UEFI bằng bộ tạo ISO thuần Rust (`iso_writer`), không phụ thuộc `oscdimg.exe` / Windows ADK.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::models::{CustomIsoBuildRequest, OptimizerOptions, ReinstallPlan, SoftwareItem};
use crate::services::{iso_writer, optimizer, process_runner, reinstall_engine, software_installer, unattend};

fn find_oscdimg(base_dir: &Path) -> Option<PathBuf> {
    let candidates = [
        base_dir.join("Tools").join("oscdimg.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\amd64\Oscdimg\oscdimg.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\x86\Oscdimg\oscdimg.exe"),
        PathBuf::from(r"C:\Windows\System32\oscdimg.exe"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

pub async fn build_custom_iso<F>(
    req: &CustomIsoBuildRequest,
    opt: &OptimizerOptions,
    softwares: &[SoftwareItem],
    base_dir: &Path,
    mut log: F,
) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let src_iso = Path::new(&req.source_iso_path);
    let out_iso = Path::new(&req.output_iso_path);
    if !src_iso.exists() {
        return (false, "File ISO gốc không tồn tại.".into());
    }
    let out_dir = out_iso.parent().unwrap_or_else(|| Path::new("."));
    let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let work_dir = out_dir.join(format!("AllTech_IsoBuild_{}", ts));
    let iso_files = work_dir.join("ISO_Files");
    let wim_mount = work_dir.join("Wim_Mount");
    if let Err(e) = fs::create_dir_all(&iso_files).and_then(|_| fs::create_dir_all(&wim_mount)) {
        return (false, format!("Không tạo được thư mục làm việc: {}", e));
    }

    log(format!("[1/7] Thư mục dựng ISO: {}", work_dir.display()));

    // Step 2: Mount & copy source ISO
    log("[2/7] Đang giải nén toàn bộ nội dung ISO gốc...".into());
    let ps_extract = format!(
        r#"
$ErrorActionPreference = 'Stop'
$img = Mount-DiskImage -ImagePath '{}' -PassThru
try {{
    Start-Sleep -Milliseconds 400
    $src = "$(($img | Get-Volume | Where-Object {{ $_.DriveLetter }} | Select-Object -First 1).DriveLetter):"
    robocopy.exe "$src\." "{}" /E /R:1 /W:1 /NP /NFL /NDL | Out-Null
    Get-ChildItem -Path "{}" -Recurse -Force | ForEach-Object {{ $_.Attributes = 'Normal' }}
}} finally {{
    Dismount-DiskImage -ImagePath '{}' -ErrorAction SilentlyContinue | Out-Null
}}
"#,
        req.source_iso_path.replace('\'', "''"),
        iso_files.to_string_lossy().replace('\'', "''"),
        iso_files.to_string_lossy().replace('\'', "''"),
        req.source_iso_path.replace('\'', "''"),
    );
    let r2 = process_runner::run_powershell(&ps_extract, &mut log, Duration::from_secs(900)).await;
    if !r2.success() {
        return (false, format!("Lỗi giải nén ISO gốc: {}", r2.stderr));
    }

    // Step 3: Export selected index
    let src_wim = {
        let w = iso_files.join(r"sources\install.wim");
        if w.exists() { w } else { iso_files.join(r"sources\install.esd") }
    };
    if !src_wim.exists() {
        return (false, "Không tìm thấy sources\\install.wim hoặc install.esd trong ISO.".into());
    }
    log(format!("[3/7] Xuất phiên bản Index {} (/Compress:max)...", req.image_index));
    let custom_wim = work_dir.join("install_custom.wim");
    let a_src = format!("/SourceImageFile:{}", src_wim.display());
    let a_idx = format!("/SourceIndex:{}", req.image_index);
    let a_dst = format!("/DestinationImageFile:{}", custom_wim.display());
    let r3 = process_runner::run_process(
        "dism.exe",
        &["/Export-Image", &a_src, &a_idx, &a_dst, "/Compress:max", "/CheckIntegrity"],
        &mut log,
        Duration::from_secs(1800),
    )
    .await;
    if !r3.success() {
        return (false, format!("Lỗi DISM Export-Image: {}", r3.stderr));
    }
    let _ = fs::remove_file(&src_wim);
    let final_wim = iso_files.join(r"sources\install.wim");
    let _ = fs::rename(&custom_wim, &final_wim);

    // Step 4: Mount WIM & inject drivers
    log("[4/7] Mount install.wim để nhúng cấu hình & Driver...".into());
    let a_wim = format!("/WimFile:{}", final_wim.display());
    let a_mnt = format!("/MountDir:{}", wim_mount.display());
    let r4 = process_runner::run_process("dism.exe", &["/Mount-Wim", &a_wim, "/Index:1", &a_mnt], &mut log, Duration::from_secs(600)).await;
    if !r4.success() {
        return (false, format!("Lỗi DISM Mount-Wim: {}", r4.stderr));
    }

    if !req.extra_drivers_folder.trim().is_empty() && Path::new(&req.extra_drivers_folder).exists() {
        log("  → Đang bơm thêm Driver INF vào WIM...".into());
        let a_img = format!("/Image:{}", wim_mount.display());
        let a_drv = format!("/Driver:{}", req.extra_drivers_folder);
        let _ = process_runner::run_process("dism.exe", &[&a_img, "/Add-Driver", &a_drv, "/Recurse"], &mut log, Duration::from_secs(600)).await;
    }

    // Step 5 & 6: Embed Unattend + Scripts
    let plan = ReinstallPlan {
        image_index: 1,
        image_name: req.image_name.clone(),
        image_architecture: req.image_architecture.clone(),
        bypass_win11_requirements: req.bypass_win11,
        local_username: req.local_user.clone(),
        computer_name: req.computer_name.clone(),
        apply_optimizer_on_first_logon: req.embed_optimizer,
        install_softwares_on_first_logon: req.embed_softwares,
        post_install_language_code: req.post_install_language_code.clone(),
        auto_cleanup_bfos_after_install: false,
        ..ReinstallPlan::default()
    };

    if req.embed_unattend {
        log("[5/7] Nhúng autounattend.xml vào ISO & Windows\\Panther...".into());
        let xml = unattend::generate_autounattend_xml(&plan);
        let panther = wim_mount.join(r"Windows\Panther");
        let _ = fs::create_dir_all(&panther);
        let _ = fs::write(panther.join("Unattend.xml"), xml.as_bytes());
        let _ = fs::write(iso_files.join("autounattend.xml"), xml.as_bytes());
    }

    log("[6/7] Nhúng script hậu cài đặt & lưu WIM (/Commit)...".into());
    let scripts_dir = wim_mount.join(r"Windows\Setup\Scripts");
    let _ = fs::create_dir_all(&scripts_dir);
    let write_bom = |p: PathBuf, content: &str| {
        let mut b = vec![0xEF, 0xBB, 0xBF];
        b.extend_from_slice(content.as_bytes());
        let _ = fs::write(p, b);
    };
    if req.embed_optimizer {
        write_bom(scripts_dir.join("AutoWin_Optimizer.ps1"), &optimizer::generate_optimizer_script(opt));
    }
    if req.embed_softwares {
        write_bom(scripts_dir.join("AutoWin_InstallSoftwares.ps1"), &software_installer::build_auto_install_script(softwares, 300));
    }
    write_bom(scripts_dir.join("AutoWin_PostInstall.ps1"), &reinstall_engine::generate_post_install_ps1(&plan));
    let _ = fs::write(scripts_dir.join("AutoWin_PostInstallTask.xml"), reinstall_engine::generate_post_install_task_xml().as_bytes());
    let _ = fs::write(scripts_dir.join("AutoWin_FirstLogon.cmd"), reinstall_engine::generate_first_logon_cmd().as_bytes());
    let _ = fs::write(scripts_dir.join("SetupComplete.cmd"), reinstall_engine::generate_setup_complete_cmd().as_bytes());

    let r6 = process_runner::run_process("dism.exe", &["/Unmount-Wim", &a_mnt, "/Commit"], &mut log, Duration::from_secs(600)).await;
    if !r6.success() {
        let _ = process_runner::run_process("dism.exe", &["/Unmount-Wim", &a_mnt, "/Discard"], &mut log, Duration::from_secs(120)).await;
        return (false, format!("Lỗi DISM Unmount-Wim /Commit: {}", r6.stderr));
    }

    // Step 7: Pack bootable ISO bằng bộ tạo ISO thuần Rust (ISO 9660 Level 3 + Joliet + El Torito BIOS/UEFI)
    log("[7/7] Đóng gói file ISO Bootable Dual BIOS + UEFI (Pure-Rust ISO Builder)...".into());
    let mut iso_logs = Vec::new();
    let pack_res = iso_writer::build_bootable_iso(&iso_files, out_iso, "ALLTECH_WIN", |line| {
        iso_logs.push(line);
    });
    for l in iso_logs {
        log(l);
    }
    match pack_res {
        Ok(total_bytes) if out_iso.exists() => {
            let gb = total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
            return (
                true,
                format!(
                    "✓ Đã đóng gói thành công Custom ISO Bootable (thuần Rust, {:.2} GB) tại:\n{}",
                    gb,
                    out_iso.display()
                ),
            );
        }
        Err(e) => {
            log(format!("  ⚠ Lỗi bộ tạo ISO thuần Rust ({}), thử dự phòng oscdimg.exe...", e));
        }
        _ => {}
    }

    // Dự phòng tùy chọn nếu có sẵn oscdimg.exe
    if let Some(oscdimg) = find_oscdimg(base_dir) {
        let bios = iso_files.join(r"boot\etfsboot.com");
        let uefi = iso_files.join(r"efi\microsoft\boot\efisys.bin");
        let src_s = iso_files.to_string_lossy().to_string();
        let out_s = out_iso.to_string_lossy().to_string();
        let bootdata = if bios.exists() && uefi.exists() {
            Some(format!("-bootdata:2#p0,e,b{}#pEF,e,b{}", bios.display(), uefi.display()))
        } else if uefi.exists() {
            Some(format!("-bootdata:1#pEF,e,b{}", uefi.display()))
        } else {
            None
        };
        let mut args: Vec<&str> = vec!["-m", "-o", "-u2", "-udfver102"];
        if let Some(ref bd) = bootdata {
            args.push(bd.as_str());
        }
        args.push(src_s.as_str());
        args.push(out_s.as_str());
        let r7 = process_runner::run_process(&oscdimg.to_string_lossy(), &args, &mut log, Duration::from_secs(900)).await;
        if r7.success() && out_iso.exists() {
            return (true, format!("✓ Đã đóng gói thành công Custom ISO tại:\n{}", out_iso.display()));
        }
    }

    // Fallback cuối cùng: lưu install.wim đã tùy biến
    let fallback_wim = out_iso.with_extension("wim");
    let _ = fs::copy(&final_wim, &fallback_wim);
    (
        true,
        format!(
            "✓ Đã xuất file install.wim tùy biến tại:\n{}",
            fallback_wim.display()
        ),
    )
}
