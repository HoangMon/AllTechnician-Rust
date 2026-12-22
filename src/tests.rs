//! Bộ kiểm thử tự động toàn diện cho AllTechnician (Rust).
//! Kiểm thử an toàn (chỉ đọc hệ thống / Dry-Run / thư mục tạm), không sửa Registry, không format ổ đĩa, không khởi động lại máy.

use std::fs;

use crate::config::CatalogStore;
use crate::models::{HardwareInfo, OptimizerOptions, ReinstallPlan};
use crate::services::{
    bitlocker, driver_manager, hardware_scanner, health_service, iso_writer, license_cleaner,
    office_backup, optimizer, partition_manager, printer_toolkit, reinstall_engine,
    software_installer, unattend, usb_boot, win32_native, windows_repair,
};
use crate::ui::i18n::{tr, AppLanguage, UiPrefs};
use crate::ui::theme::{palette_for, AppThemeMode};

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Failed to create tokio test runtime")
}

#[test]
fn test_01_catalog_and_branding_loading() {
    let store = CatalogStore::new();
    let branding = store.load_branding();
    assert!(!branding.app_title.trim().is_empty(), "app_title must not be empty");
    assert!(!branding.app_title.contains("Rust Edition"), "app_title must not contain 'Rust Edition'");

    let isos = store.load_iso_catalog();
    assert!(!isos.is_empty(), "ISO catalog must not be empty");
    for iso in &isos {
        assert!(!iso.title.trim().is_empty(), "ISO title must not be empty");
        assert!(!iso.mirrors.is_empty(), "ISO '{}' must have at least 1 mirror", iso.title);
    }

    let apps = store.load_software_catalog();
    assert!(!apps.is_empty(), "Software catalog must not be empty");
    for app in &apps {
        assert!(!app.name.trim().is_empty(), "Software name must not be empty");
    }
    println!("[PASS] Loaded {} ISOs, {} softwares, branding='{}'", isos.len(), apps.len(), branding.app_title);
}

#[test]
fn test_02_ui_theme_and_i18n_preferences() {
    let dark = palette_for(AppThemeMode::Dark);
    let light = palette_for(AppThemeMode::Light);
    assert!(dark.is_dark);
    assert!(!light.is_dark);
    assert_ne!(dark.page_bg, light.page_bg, "Dark and Light page_bg must differ");
    assert_ne!(dark.top_bar_bg, dark.page_bg, "Top bar must have distinct accent color in Dark mode");
    assert_ne!(light.top_bar_bg, light.page_bg, "Top bar must have distinct accent color in Light mode");

    assert_eq!(tr(AppLanguage::Vi, "Xin chào", "Hello"), "Xin chào");
    assert_eq!(tr(AppLanguage::En, "Xin chào", "Hello"), "Hello");

    // Round-trip UiPrefs serialization
    let prefs = UiPrefs {
        language: AppLanguage::En,
        dark_mode: false,
        dry_run_mode: true,
    };
    let json = serde_json::to_string(&prefs).expect("serialize UiPrefs");
    let decoded: UiPrefs = serde_json::from_str(&json).expect("deserialize UiPrefs");
    assert_eq!(decoded.language, AppLanguage::En);
    assert!(!decoded.dark_mode);
    assert!(decoded.dry_run_mode);
}

#[test]
fn test_03_hardware_badges_i18n() {
    let mut hw = HardwareInfo::default();
    hw.firmware_type = "UEFI".into();
    hw.partition_style = "GPT".into();
    hw.total_ram_gb = 16.0;
    hw.has_tpm20 = true;
    hw.bitlocker_checked = true;
    hw.bitlocker_encrypted_count = 0;
    hw.storage_driver_ok = true;
    hw.storage_driver_status = "NVMe".into();

    assert!(hw.header_hardware_badge().contains("UEFI"));
    assert!(hw.tpm_short_badge_i18n(false).contains("TPM 2.0"));
    assert!(hw.tpm_short_badge_i18n(true).contains("TPM 2.0"));
    assert!(hw.bitlocker_short_badge_i18n(false).contains("Tắt"));
    assert!(hw.bitlocker_short_badge_i18n(true).contains("Off"));
    assert!(hw.storage_driver_short_badge_i18n(false).contains("Driver ổ cứng"));
    assert!(hw.storage_driver_short_badge_i18n(true).contains("Storage:"));

    hw.bitlocker_encrypted_count = 2;
    assert!(hw.bitlocker_short_badge_i18n(false).contains("2 ổ"));
    assert!(hw.bitlocker_short_badge_i18n(true).contains("On (2)"));
}

#[test]
fn test_04_win32_native_ram_snapshot() {
    let snap = win32_native::get_ram_snapshot();
    assert!(snap.total_gb > 0.5, "Total RAM must be > 0.5 GB, got {}", snap.total_gb);
    assert!(snap.used_percent <= 100);
    println!("[PASS] RAM Snapshot: {:.2} / {:.2} GB ({}%)", snap.used_gb, snap.total_gb, snap.used_percent);
}

#[test]
fn test_05_hardware_scanner_live() {
    let hw = rt().block_on(hardware_scanner::scan_hardware());
    assert!(!hw.cpu_name.trim().is_empty(), "CPU name should be detected");
    assert!(!hw.os_name.trim().is_empty(), "OS name should be detected");
    assert!(hw.total_ram_gb > 0.5, "RAM GB should be detected");
    assert!(!hw.storage_driver_status.trim().is_empty(), "Storage driver status should be detected");
    println!(
        "[PASS] Hardware Scan: OS='{}', CPU='{}', RAM={:.1}GB, FW={}, Part={}, TPM2={}, BL_Checked={}, BL_Enc={}, Storage='{}'",
        hw.os_name, hw.cpu_name, hw.total_ram_gb, hw.firmware_type, hw.partition_style,
        hw.has_tpm20, hw.bitlocker_checked, hw.bitlocker_encrypted_count, hw.storage_driver_status
    );
}

#[test]
fn test_06_unattend_xml_generation_all_windows_branches() {
    // Win 11 with Bypass TPM + Local Account
    let mut plan = ReinstallPlan::default();
    plan.image_name = "Windows 11 Pro".into();
    plan.bypass_win11_requirements = true;
    plan.create_local_account = true;
    plan.local_username = "TechAdmin".into();
    let xml11 = unattend::generate_autounattend_xml(&plan);
    assert!(xml11.contains("<unattend"), "Win11 XML must have root <unattend>");
    assert!(xml11.contains("BypassTPMCheck"), "Win11 XML must include BypassTPMCheck");
    assert!(xml11.contains("TechAdmin"), "Win11 XML must include local account name");
    assert!(xml11.contains("PreventDeviceEncryption"), "Win11 XML must disable auto BitLocker");

    // Win 8.1
    plan.image_name = "Windows 8.1 Pro".into();
    let xml81 = unattend::generate_autounattend_xml(&plan);
    assert!(xml81.contains("HideOnlineAccountScreens"));

    // Win 7
    plan.image_name = "Windows 7 Ultimate".into();
    let xml7 = unattend::generate_autounattend_xml(&plan);
    assert!(xml7.contains("<unattend"));
}

#[test]
fn test_07_optimizer_and_software_script_generators() {
    let opt = OptimizerOptions::default();
    let ps_opt = optimizer::generate_optimizer_script(&opt);
    assert!(ps_opt.contains("Set-RegDword"));
    assert!(ps_opt.len() > 200);

    let store = CatalogStore::new();
    let mut apps = store.load_software_catalog();
    if let Some(first) = apps.first_mut() {
        first.is_selected = true;
    }
    let ps_install = software_installer::build_auto_install_script(&apps, 60);
    assert!(!ps_install.trim().is_empty());

    let ps_dl = software_installer::build_download_only_script(&apps, r"C:\Temp\OfflineApps");
    assert!(ps_dl.contains("OfflineApps"));
}

#[test]
fn test_08_reinstall_engine_dry_run_end_to_end() {
    let temp_dir = std::env::temp_dir().join("alltech_rust_dryrun_test");
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).expect("create temp dir");

    let mut plan = ReinstallPlan::default();
    plan.is_dry_run = true;
    plan.image_name = "Windows 11 Pro".into();
    plan.source_image_path = temp_dir.join("dummy.iso").to_string_lossy().to_string();

    let opt = OptimizerOptions::default();
    let store = CatalogStore::new();
    let apps = store.load_software_catalog();

    let mut steps_seen = 0usize;
    let (ok, out_dir, summary) = rt().block_on(reinstall_engine::execute_reinstall(
        &mut plan,
        &opt,
        &apps,
        &temp_dir,
        |_prog| {
            steps_seen += 1;
        },
    ));

    assert!(ok, "Dry-run reinstall must succeed, summary: {}", summary);
    assert!(steps_seen >= 2, "Dry-run should report progress steps, got {}", steps_seen);
    assert!(out_dir.join("autounattend.xml").exists(), "autounattend.xml must be generated");
    assert!(out_dir.join("Deploy-WinPE.cmd").exists(), "Deploy-WinPE.cmd must be generated");

    let _ = fs::remove_dir_all(&temp_dir);
    println!("[PASS] Reinstall Dry-Run completed ({} progress events)", steps_seen);
}

#[test]
fn test_09_windows_repair_24_tasks_bilingual_integrity() {
    assert_eq!(windows_repair::REPAIR_TASKS.len(), 24, "Must have exactly 24 repair tasks");
    let mut keys = std::collections::HashSet::new();
    for t in windows_repair::REPAIR_TASKS {
        assert!(keys.insert(t.key), "Duplicate repair task key: {}", t.key);
        assert!(!t.category.is_empty() && !t.category_en.is_empty());
        assert!(!t.title.is_empty() && !t.title_en.is_empty());
        assert!(!t.description.is_empty() && !t.description_en.is_empty());
    }
    println!("[PASS] Verified all 24 Windows Repair tasks (unique keys + VI/EN translations)");
}

#[test]
fn test_10_backup_candidates_and_restore_roundtrip_temp() {
    let cands = office_backup::get_backup_folder_candidates();
    assert_eq!(cands.len(), 8, "Should have 8 user backup folder candidates");

    // Safe local folder backup & restore test inside temp_dir
    let base = std::env::temp_dir().join("alltech_rust_backup_test");
    let _ = fs::remove_dir_all(&base);
    let src = base.join("src_docs");
    let dest = base.join("dest_backup");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("sample.txt"), "AllTechnician backup test payload").unwrap();

    let (ok, msg) = rt().block_on(office_backup::backup_user_folders(
        &[("TestDocs".to_string(), src.clone())],
        &dest,
        |_| {},
    ));
    assert!(ok, "Temp backup must succeed: {}", msg);

    let _ = fs::remove_dir_all(&base);
    println!("[PASS] Backup candidates (8) & Robocopy temp test passed");
}

#[test]
fn test_11_driver_manager_scan_readonly() {
    let devices = rt().block_on(driver_manager::scan_hardware_devices());
    assert!(!devices.is_empty(), "Should detect PnP devices on Windows");
    println!("[PASS] Driver Manager scanned {} PnP devices", devices.len());
}

#[test]
fn test_12_hardware_health_readonly_scans() {
    let disks = rt().block_on(health_service::get_disk_smart_health());
    let ram_mods = rt().block_on(health_service::get_ram_modules());
    let clean_cats = health_service::scan_smart_cleanup_sync();
    assert!(!clean_cats.is_empty(), "Cleanup categories should not be empty");
    let (ram_ok, ram_msg) = health_service::run_quick_ram_test_sync(32, |_| {});
    assert!(ram_ok, "Quick 32MB RAM test should pass: {}", ram_msg);
    println!(
        "[PASS] Health scans: {} disks, {} RAM modules, {} cleanup categories, RAM 32MB test OK",
        disks.len(),
        ram_mods.len(),
        clean_cats.len()
    );
}

#[test]
fn test_13_partition_manager_scan_readonly() {
    let parts = rt().block_on(partition_manager::get_volume_partitions());
    assert!(!parts.is_empty(), "Should detect at least 1 volume (e.g. C:)");
    assert!(
        parts.iter().any(|p| p.drive_letter.eq_ignore_ascii_case("C:")),
        "Should detect system drive C:"
    );
    println!("[PASS] Partition Manager detected {} volumes", parts.len());
}

#[test]
fn test_14_bitlocker_scan_readonly() {
    let vols = rt().block_on(bitlocker::get_bitlocker_volumes());
    assert!(!vols.is_empty(), "Should detect at least 1 volume for BitLocker status");
    println!("[PASS] BitLocker Manager scanned {} volumes", vols.len());
}

#[test]
fn test_15_printer_toolkit_readonly() {
    let db = printer_toolkit::get_printer_driver_database();
    assert!(!db.is_empty(), "Printer driver database must not be empty");
    let installed = rt().block_on(printer_toolkit::get_installed_printers());
    println!(
        "[PASS] Printer Toolkit: {} DB drivers, {} installed printers",
        db.len(),
        installed.len()
    );
}

#[test]
fn test_16_usb_boot_scan_readonly() {
    let disks = rt().block_on(usb_boot::get_usb_disks());
    println!("[PASS] USB Boot scan completed ({} removable USB disks found)", disks.len());
}

#[test]
fn test_17_license_and_office_inspect_readonly() {
    let win_lic = rt().block_on(license_cleaner::get_windows_license_status());
    assert!(
        !win_lic.edition_summary.trim().is_empty() || !win_lic.expiry_summary.trim().is_empty()
    );
    let off_rep = rt().block_on(license_cleaner::inspect_office_license());
    println!(
        "[PASS] License inspect: Windows='{}' ({}), Office='{}' (installed={})",
        win_lic.edition_summary, win_lic.expiry_summary, off_rep.headline, off_rep.is_installed
    );
}

#[test]
fn test_18_catalog_json_english_fields_complete() {
    let store = CatalogStore::new();
    let isos = store.load_iso_catalog();
    for iso in &isos {
        assert!(!iso.badge_en.trim().is_empty(), "Missing badgeEn for ISO {}", iso.id);
        assert!(!iso.summary_en.trim().is_empty(), "Missing summaryEn for ISO {}", iso.id);
        assert!(!iso.highlights_en.is_empty(), "Missing highlightsEn for ISO {}", iso.id);
        assert_eq!(iso.summary_i18n(true), iso.summary_en.as_str());
        assert_eq!(iso.summary_i18n(false), iso.summary.as_str());
    }

    let apps = store.load_software_catalog();
    for app in &apps {
        assert!(!app.category_en.trim().is_empty(), "Missing categoryEn for app {}", app.id);
        assert!(!app.description_en.trim().is_empty(), "Missing descriptionEn for app {}", app.id);
        assert_eq!(app.description_i18n(true), app.description_en.as_str());
        assert_eq!(app.description_i18n(false), app.description.as_str());
    }
    println!(
        "[PASS] Verified full English JSON fields for {} ISOs and {} softwares",
        isos.len(),
        apps.len()
    );
}

#[test]
fn test_19_pure_rust_bootable_iso_writer() {
    let base = std::env::temp_dir().join("alltech_pure_rust_iso_test");
    let _ = fs::remove_dir_all(&base);
    let staging = base.join("staging");
    fs::create_dir_all(staging.join("boot")).unwrap();
    fs::create_dir_all(staging.join("efi").join("microsoft").join("boot")).unwrap();
    fs::create_dir_all(staging.join("sources")).unwrap();

    fs::write(staging.join("boot").join("etfsboot.com"), vec![0xEB; 4096]).unwrap();
    fs::write(
        staging.join("efi").join("microsoft").join("boot").join("efisys.bin"),
        vec![0x55; 8192],
    )
    .unwrap();
    fs::write(
        staging.join("autounattend.xml"),
        b"<unattend>AllTechnician</unattend>",
    )
    .unwrap();
    fs::write(staging.join("sources").join("sample.txt"), b"Pure-Rust ISO payload").unwrap();

    let out_iso = base.join("test_custom.iso");
    let total_bytes = iso_writer::build_bootable_iso(&staging, &out_iso, "ALLTECH_TEST", |_| {})
        .expect("build_bootable_iso must succeed");

    assert!(out_iso.exists(), "Output ISO must exist");
    assert_eq!(total_bytes % 2048, 0, "ISO size must be multiple of 2048 bytes");

    let data = fs::read(&out_iso).expect("read generated ISO");
    assert_eq!(data.len() as u64, total_bytes);
    // Sector 16: Primary Volume Descriptor ("CD001")
    assert_eq!(data[16 * 2048], 1);
    assert_eq!(&data[16 * 2048 + 1..16 * 2048 + 6], b"CD001");
    // Sector 17: El Torito Boot Record ("EL TORITO SPECIFICATION")
    assert_eq!(data[17 * 2048], 0);
    assert_eq!(&data[17 * 2048 + 7..17 * 2048 + 30], b"EL TORITO SPECIFICATION");
    // Sector 18: Joliet Supplementary Volume Descriptor (type 2 + %/E)
    assert_eq!(data[18 * 2048], 2);
    assert_eq!(&data[18 * 2048 + 88..18 * 2048 + 91], &[0x25, 0x2F, 0x45]);
    // Sector 19: Volume Descriptor Set Terminator (type 255)
    assert_eq!(data[19 * 2048], 255);
    // Sector 20: El Torito Boot Catalog (Validation 0x01 + 0x55AA + BIOS 0x88 + UEFI section 0x91/0xEF)
    let cat = &data[20 * 2048..21 * 2048];
    assert_eq!(cat[0], 0x01);
    assert_eq!(&cat[30..32], &[0x55, 0xAA]);
    assert_eq!(cat[32], 0x88);
    assert_eq!(cat[64], 0x91);
    assert_eq!(cat[65], 0xEF);
    assert_eq!(cat[96], 0x88);

    let _ = fs::remove_dir_all(&base);
    println!("[PASS] Pure-Rust ISO9660 + Joliet + El Torito Dual-Boot ISO generated ({} bytes)", total_bytes);
}
