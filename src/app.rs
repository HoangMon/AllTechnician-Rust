//! Trung tâm điều phối trạng thái ứng dụng (`AllTechnicianApp`), Sidebar 15 màn hình,
//! Top Bar và cầu nối bất đồng bộ (`tokio` -> `egui`) giúp UI luôn mượt 60 FPS không bao giờ đơ.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use egui::{Color32, CornerRadius, Frame, Margin, RichText, Stroke, Vec2};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use crate::config::CatalogStore;
use crate::models::{
    BitLockerVolumeInfo, BrandingConfig, CustomIsoBuildRequest, DiskHealthInfo,
    DownloadProgressInfo, HardwareDeviceInfo, HardwareInfo, InstalledPrinterInfo, IsoCatalogItem,
    MirrorProbeResult, MsCatalogDriverItem, OfficeLicenseReport, OptimizerOptions,
    PrinterDriverEntry, RamModuleInfo, RamSnapshot, ReinstallPlan, ReinstallProgress,
    SmartCleanupCategory, SoftwareItem, UsbDiskInfo, VolumePartitionInfo, WimImageEdition,
    WindowsLicenseInfo,
};
use crate::services::office_backup::BackupFolderCandidate;
use crate::services::{hardware_scanner, printer_toolkit, software_installer, win32_native};
use crate::ui::dialogs::{self, ActiveDialog, ConfirmAction, DialogAction};
use crate::ui::i18n::{tr, AppLanguage, UiPrefs};
use crate::ui::theme::{self, AppThemeMode, ThemePalette};
use crate::ui::{components, views};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavPage {
    Home,
    Reinstall,
    IsoCatalog,
    OptimizerSoftware,
    OfficeToolkit,
    CustomIso,
    DriverManager,
    HardwareHealth,
    WindowsRepair,
    BackupRestore,
    PartitionManager,
    PrinterToolkit,
    UsbBoot,
    LicenseClean,
    BitLocker,
    Settings,
}

impl NavPage {
    pub fn is_dark(&self) -> bool {
        matches!(self, NavPage::IsoCatalog | NavPage::OptimizerSoftware)
    }
}

/// Sự kiện gửi từ các tác vụ nền `tokio` về luồng UI `egui`.
pub enum AppEvent {
    HardwareScanned(HardwareInfo),
    WimInspected {
        editions: Vec<WimImageEdition>,
        info: String,
        for_custom_iso: bool,
    },
    ReinstallStep(ReinstallProgress),
    ReinstallDone {
        ok: bool,
        summary: String,
    },
    MirrorProbed(MirrorProbeResult),
    DownloadProgress(DownloadProgressInfo),
    DownloadFinished(Result<PathBuf, String>),
    DriversScanned(Vec<HardwareDeviceInfo>),
    MsCatalogSearched(Vec<MsCatalogDriverItem>),
    DiskSmartScanned(Vec<DiskHealthInfo>),
    RamModulesScanned(Vec<RamModuleInfo>),
    CleanupScanned(Vec<SmartCleanupCategory>),
    PartitionsScanned(Vec<VolumePartitionInfo>),
    PrintersScanned(Vec<InstalledPrinterInfo>),
    UsbDisksScanned(Vec<UsbDiskInfo>),
    LicenseScanned(WindowsLicenseInfo),
    OfficeLicenseScanned(OfficeLicenseReport),
    BitLockerScanned(Vec<BitLockerVolumeInfo>),
    BackupCandidatesScanned(Vec<BackupFolderCandidate>),
    LogLine {
        page: NavPage,
        line: String,
    },
    TaskFinished {
        page: NavPage,
        ok: bool,
        message: String,
    },
}

#[derive(Debug, Clone)]
pub struct GlobalDownloadState {
    pub active: bool,
    pub finished: bool,
    pub failed: bool,
    pub title: String,
    pub status_text: String,
    pub percent: Option<f32>,
    pub source_page: NavPage,
}

pub struct AllTechnicianApp {
    pub rt: Arc<tokio::runtime::Runtime>,
    pub store: CatalogStore,
    pub tx: UnboundedSender<AppEvent>,
    pub rx: UnboundedReceiver<AppEvent>,

    // Global shell state
    pub theme_mode: AppThemeMode,
    pub lang: AppLanguage,
    pub current_page: NavPage,
    pub branding: BrandingConfig,
    pub hardware: HardwareInfo,
    pub is_scanning_hw: bool,
    pub is_dry_run: bool,
    pub active_dialog: Option<ActiveDialog>,
    pub global_dl: Option<GlobalDownloadState>,
    pub sidebar_search: String,
    pub home_tab: usize,
    pub page_transition_from: NavPage,
    pub page_transition_start: Option<std::time::Instant>,

    // Shared catalogs & options
    pub iso_catalog: Vec<IsoCatalogItem>,
    pub software_catalog: Vec<SoftwareItem>,
    pub optimizer_options: OptimizerOptions,

    // Per-view state (organized cleanly by feature)
    pub reinstall_plan: ReinstallPlan,
    pub reinstall_editions: Vec<WimImageEdition>,
    pub reinstall_info_msg: String,
    pub reinstall_progress: f32,
    pub reinstall_status: String,
    pub reinstall_logs: Vec<String>,
    pub reinstall_busy: bool,

    // ISO Catalog state
    pub iso_filter_cat: String,
    pub iso_search: String,
    pub iso_selected_idx: usize,
    pub iso_mirror_idx: usize,
    pub iso_custom_url: String,
    pub iso_download_dir: String,
    pub iso_probe_result: Option<MirrorProbeResult>,
    pub iso_dl_progress: Option<DownloadProgressInfo>,
    pub iso_dl_target_id: Option<String>,
    pub iso_dl_target_title: Option<String>,
    pub iso_dl_cancel: Option<Arc<AtomicBool>>,
    pub iso_dl_busy: bool,

    // Optimizer & Software state
    pub opt_tab_software: bool,
    pub sw_search: String,
    pub sw_busy: bool,
    pub sw_logs: Vec<String>,

    // Office Toolkit state
    pub office_product_idx: usize,
    pub office_arch_idx: usize,
    pub office_lang_idx: usize,
    pub office_add_project: bool,
    pub office_add_visio: bool,
    pub office_only_core: bool,
    pub office_report: Option<OfficeLicenseReport>,
    pub office_logs: Vec<String>,
    pub office_busy: bool,

    // Custom ISO Builder state
    pub custom_iso_req: CustomIsoBuildRequest,
    pub custom_iso_editions: Vec<WimImageEdition>,
    pub custom_iso_logs: Vec<String>,
    pub custom_iso_busy: bool,

    // Driver Manager state
    pub driver_devices: Vec<HardwareDeviceInfo>,
    pub driver_only_missing: bool,
    pub driver_catalog_query: String,
    pub driver_catalog_results: Vec<MsCatalogDriverItem>,
    pub driver_logs: Vec<String>,
    pub driver_busy: bool,

    // Hardware Health state
    pub health_ram_snap: RamSnapshot,
    pub health_disks: Vec<DiskHealthInfo>,
    pub health_ram_modules: Vec<RamModuleInfo>,
    pub health_ram_test_mb: i32,
    pub health_cleanup_cats: Vec<SmartCleanupCategory>,
    pub health_logs: Vec<String>,
    pub health_busy: bool,

    // Windows Repair state
    pub repair_search: String,
    pub repair_logs: Vec<String>,
    pub repair_busy: bool,

    // Backup & Restore state
    pub backup_candidates: Vec<BackupFolderCandidate>,
    pub backup_dest_dir: String,
    pub restore_src_dir: String,
    pub restore_point_name: String,
    pub backup_logs: Vec<String>,
    pub backup_busy: bool,

    // Partition Manager state
    pub partitions: Vec<VolumePartitionInfo>,
    pub part_selected_drive: String,
    pub part_split_gb: i32,
    pub part_split_label: String,
    pub part_auto_merge: bool,
    pub part_logs: Vec<String>,
    pub part_busy: bool,

    // Printer Toolkit state
    pub installed_printers: Vec<InstalledPrinterInfo>,
    pub printer_db: Vec<PrinterDriverEntry>,
    pub printer_brand_filter: String,
    pub printer_search: String,
    pub printer_logs: Vec<String>,
    pub printer_busy: bool,

    // USB Boot state
    pub usb_disks: Vec<UsbDiskInfo>,
    pub usb_selected_idx: usize,
    pub usb_mode_winpe_dual: bool,
    pub usb_use_fat32_gpt: bool,
    pub usb_win_iso: String,
    pub usb_pe_iso: String,
    pub usb_logs: Vec<String>,
    pub usb_busy: bool,

    // License Clean state
    pub license_info: WindowsLicenseInfo,
    pub license_logs: Vec<String>,
    pub license_busy: bool,

    // BitLocker state
    pub bitlocker_vols: Vec<BitLockerVolumeInfo>,
    pub bitlocker_logs: Vec<String>,
    pub bitlocker_busy: bool,
}

impl AllTechnicianApp {
    pub fn new(rt: Arc<tokio::runtime::Runtime>, ctx: &egui::Context) -> Self {
        let store = CatalogStore::new();
        let branding = store.load_branding();
        let ui_prefs = store.load_ui_prefs();
        let iso_catalog = store.load_iso_catalog();
        let mut software_catalog = store.load_software_catalog();
        software_installer::refresh_installed_state(&mut software_catalog);
        let optimizer_options = store.load_optimizer_options();

        let (tx, rx) = mpsc::unbounded_channel();
        let default_dl = store
            .base_dir()
            .join(&branding.default_download_folder)
            .to_string_lossy()
            .to_string();

        let initial_hw = hardware_scanner::scan_hardware_instant();
        let mut initial_plan = ReinstallPlan::default();
        initial_plan.target_drive = initial_hw.system_drive.clone();
        initial_plan.staging_drive = initial_hw.staging_drive.clone();
        initial_plan.firmware_type = initial_hw.firmware_type.clone();
        initial_plan.partition_style = initial_hw.partition_style.clone();
        initial_plan.is_dry_run = ui_prefs.dry_run_mode;

        let mut app = Self {
            rt,
            store,
            tx,
            rx,
            theme_mode: ui_prefs.theme_mode(),
            lang: ui_prefs.language,
            current_page: NavPage::Home,
            is_dry_run: ui_prefs.dry_run_mode,
            branding,
            hardware: initial_hw,
            is_scanning_hw: true,
            active_dialog: None,
            global_dl: None,
            sidebar_search: String::new(),
            home_tab: 0,
            page_transition_from: NavPage::Home,
            page_transition_start: None,
            iso_catalog,
            software_catalog,
            optimizer_options,

            reinstall_plan: initial_plan,
            reinstall_editions: Vec::new(),
            reinstall_info_msg: tr(
                ui_prefs.language,
                "Chưa chọn file bộ cài ISO / WIM / ESD.",
                "No ISO / WIM / ESD installer file selected.",
            )
            .to_string(),
            reinstall_progress: 0.0,
            reinstall_status: tr(ui_prefs.language, "Sẵn sàng", "Ready").to_string(),
            reinstall_logs: Vec::new(),
            reinstall_busy: false,

            iso_filter_cat: "Tất cả".to_string(),
            iso_search: String::new(),
            iso_selected_idx: 0,
            iso_mirror_idx: 0,
            iso_custom_url: String::new(),
            iso_download_dir: default_dl,
            iso_probe_result: None,
            iso_dl_progress: None,
            iso_dl_target_id: None,
            iso_dl_target_title: None,
            iso_dl_cancel: None,
            iso_dl_busy: false,

            opt_tab_software: false,
            sw_search: String::new(),
            sw_busy: false,
            sw_logs: Vec::new(),

            office_product_idx: 0,
            office_arch_idx: 0,
            office_lang_idx: 0,
            office_add_project: false,
            office_add_visio: false,
            office_only_core: true,
            office_report: None,
            office_logs: Vec::new(),
            office_busy: false,

            custom_iso_req: CustomIsoBuildRequest::default(),
            custom_iso_editions: Vec::new(),
            custom_iso_logs: Vec::new(),
            custom_iso_busy: false,

            driver_devices: Vec::new(),
            driver_only_missing: false,
            driver_catalog_query: String::new(),
            driver_catalog_results: Vec::new(),
            driver_logs: Vec::new(),
            driver_busy: false,

            health_ram_snap: win32_native::get_ram_snapshot(),
            health_disks: Vec::new(),
            health_ram_modules: Vec::new(),
            health_ram_test_mb: 512,
            health_cleanup_cats: Vec::new(),
            health_logs: Vec::new(),
            health_busy: false,

            repair_search: String::new(),
            repair_logs: Vec::new(),
            repair_busy: false,

            backup_candidates: crate::services::office_backup::get_backup_folder_candidates_fast(),
            backup_dest_dir: r"D:\AllTech_Backup".to_string(),
            restore_src_dir: String::new(),
            restore_point_name: "AllTechnician Safe Backup Point".to_string(),
            backup_logs: Vec::new(),
            backup_busy: false,

            partitions: Vec::new(),
            part_selected_drive: "C:".to_string(),
            part_split_gb: 50,
            part_split_label: "Data".to_string(),
            part_auto_merge: true,
            part_logs: Vec::new(),
            part_busy: false,

            installed_printers: Vec::new(),
            printer_db: printer_toolkit::get_printer_driver_database(),
            printer_brand_filter: "Tất cả".to_string(),
            printer_search: String::new(),
            printer_logs: Vec::new(),
            printer_busy: false,

            usb_disks: Vec::new(),
            usb_selected_idx: 0,
            usb_mode_winpe_dual: false,
            usb_use_fat32_gpt: true,
            usb_win_iso: String::new(),
            usb_pe_iso: String::new(),
            usb_logs: Vec::new(),
            usb_busy: false,

            license_info: WindowsLicenseInfo::default(),
            license_logs: Vec::new(),
            license_busy: false,

            bitlocker_vols: Vec::new(),
            bitlocker_logs: Vec::new(),
            bitlocker_busy: false,
        };

        app.trigger_hardware_scan(ctx.clone());
        // Tính dung lượng 8 thư mục sao lưu ở luồng nền để không chặn mở cửa sổ trên VM / ARM64
        {
            let tx_b = app.tx.clone();
            let ctx_b = ctx.clone();
            app.rt.spawn_blocking(move || {
                let list = crate::services::office_backup::get_backup_folder_candidates();
                let _ = tx_b.send(AppEvent::BackupCandidatesScanned(list));
                ctx_b.request_repaint();
            });
        }
        app
    }

    pub fn trigger_hardware_scan(&mut self, ctx: egui::Context) {
        self.is_scanning_hw = true;
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            let info = hardware_scanner::scan_hardware().await;
            let _ = tx.send(AppEvent::HardwareScanned(info));
            ctx.request_repaint();
        });
    }

    pub fn navigate(&mut self, page: NavPage) {
        self.current_page = page;
    }

    pub fn ask_confirm(
        &mut self,
        title: impl Into<String>,
        body: impl Into<String>,
        confirm_label: impl Into<String>,
        is_danger: bool,
        action: ConfirmAction,
    ) {
        self.active_dialog = Some(ActiveDialog::Confirm {
            title: title.into(),
            body: body.into(),
            confirm_label: confirm_label.into(),
            is_danger,
            action,
        });
    }

    pub fn request_enable_real_mode(&mut self) {
        let lang = self.lang;
        self.ask_confirm(
            tr(
                lang,
                "⚠ Cảnh Báo: Chuyển Sang Chế Độ CÀI THẬT (REAL MODE)",
                "⚠ Warning: Switch to REAL MODE",
            ),
            tr(
                lang,
                "Bạn sắp tắt chế độ DRY-RUN và chuyển sang REAL MODE!\n\nỞ chế độ REAL MODE, quy trình Cài Win 1-Click sẽ trực tiếp can thiệp vào phân vùng ổ cứng, tạo vùng đệm BFOS và chỉnh sửa BCD Bootloader để khởi động lại vào WinPE cài mới Windows.\n\nHãy đảm bảo bạn đã sao lưu dữ liệu quan trọng trước khi tiếp tục!",
                "You are about to disable DRY-RUN and switch to REAL MODE!\n\nIn REAL MODE, 1-Click Windows Reinstall will directly modify disk partitions, create BFOS staging, and update the BCD bootloader to reboot into WinPE and reinstall Windows.\n\nPlease make sure all important data is backed up before proceeding!",
            ),
            tr(lang, "⚠ Xác Nhận Bật REAL MODE", "⚠ Confirm Enable REAL MODE"),
            true,
            ConfirmAction::EnableRealMode,
        );
    }

    pub fn start_global_download(
        &mut self,
        title: String,
        status_text: String,
        percent: Option<f32>,
        source_page: NavPage,
    ) {
        self.global_dl = Some(GlobalDownloadState {
            active: true,
            finished: false,
            failed: false,
            title,
            status_text,
            percent,
            source_page,
        });
    }

    pub fn navigate_reinstall_with_iso(&mut self, iso_path: String, ctx: egui::Context) {
        self.reinstall_plan.source_image_path = iso_path.clone();
        self.current_page = NavPage::Reinstall;
        self.inspect_image_async(iso_path, false, ctx);
    }

    pub fn inspect_image_async(&mut self, path: String, for_custom_iso: bool, ctx: egui::Context) {
        if !for_custom_iso {
            self.reinstall_info_msg = tr(
                self.lang,
                "Đang đọc danh sách phiên bản Windows bên trong bộ cài...",
                "Reading Windows editions inside the installer image...",
            )
            .to_string();
        }
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            let (editions, info) =
                crate::services::iso_inspector::inspect_image(&PathBuf::from(&path)).await;
            let _ = tx.send(AppEvent::WimInspected {
                editions,
                info,
                for_custom_iso,
            });
            ctx.request_repaint();
        });
    }

    pub fn ensure_admin(&mut self, feature: &str) -> bool {
        if self.hardware.is_administrator {
            return true;
        }
        let lang = self.lang;
        self.active_dialog = Some(ActiveDialog::Message {
            title: tr(lang, "🛡 Cần quyền Administrator", "🛡 Administrator Privileges Required").to_string(),
            body: if lang == AppLanguage::En {
                format!(
                    "{} requires Administrator privileges to run safely on Windows.\n\nClick '⚡ Run as Administrator' at the bottom of the left sidebar!",
                    feature
                )
            } else {
                format!(
                    "{} yêu cầu quyền Administrator để thực thi an toàn trên Windows.\n\nHãy bấm nút '⚡ Chạy quyền Administrator' ở góc dưới thanh bên trái!",
                    feature
                )
            },
            is_error: true,
        });
        false
    }

    fn push_log(&mut self, page: NavPage, line: String) {
        let target = match page {
            NavPage::Reinstall => &mut self.reinstall_logs,
            NavPage::OptimizerSoftware => &mut self.sw_logs,
            NavPage::OfficeToolkit => &mut self.office_logs,
            NavPage::CustomIso => &mut self.custom_iso_logs,
            NavPage::DriverManager => &mut self.driver_logs,
            NavPage::HardwareHealth => &mut self.health_logs,
            NavPage::WindowsRepair => &mut self.repair_logs,
            NavPage::BackupRestore => &mut self.backup_logs,
            NavPage::PartitionManager => &mut self.part_logs,
            NavPage::PrinterToolkit => &mut self.printer_logs,
            NavPage::UsbBoot => &mut self.usb_logs,
            NavPage::LicenseClean => &mut self.license_logs,
            NavPage::BitLocker => &mut self.bitlocker_logs,
            _ => return,
        };
        target.push(line);
        if target.len() > 2000 {
            target.drain(0..500);
        }
    }

    fn set_busy(&mut self, page: NavPage, busy: bool) {
        match page {
            NavPage::Reinstall => self.reinstall_busy = busy,
            NavPage::OptimizerSoftware => self.sw_busy = busy,
            NavPage::OfficeToolkit => self.office_busy = busy,
            NavPage::CustomIso => self.custom_iso_busy = busy,
            NavPage::DriverManager => self.driver_busy = busy,
            NavPage::HardwareHealth => self.health_busy = busy,
            NavPage::WindowsRepair => self.repair_busy = busy,
            NavPage::BackupRestore => self.backup_busy = busy,
            NavPage::PartitionManager => self.part_busy = busy,
            NavPage::PrinterToolkit => self.printer_busy = busy,
            NavPage::UsbBoot => self.usb_busy = busy,
            NavPage::LicenseClean => self.license_busy = busy,
            NavPage::BitLocker => self.bitlocker_busy = busy,
            _ => {}
        }
    }

    fn drain_events(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                AppEvent::HardwareScanned(hw) => {
                    self.reinstall_plan.target_drive = hw.system_drive.clone();
                    self.reinstall_plan.staging_drive = hw.staging_drive.clone();
                    self.reinstall_plan.firmware_type = hw.firmware_type.clone();
                    self.reinstall_plan.partition_style = hw.partition_style.clone();
                    self.hardware = hw;
                    self.is_scanning_hw = false;
                }
                AppEvent::WimInspected {
                    editions,
                    info,
                    for_custom_iso,
                } => {
                    if for_custom_iso {
                        if let Some(first) = editions.first() {
                            self.custom_iso_req.image_index = first.index;
                            self.custom_iso_req.image_name = first.name.clone();
                            self.custom_iso_req.image_architecture = first.architecture.clone();
                        }
                        self.custom_iso_editions = editions;
                        self.custom_iso_logs.push(info);
                    } else {
                        if let Some(first) = editions.first() {
                            self.reinstall_plan.image_index = first.index;
                            self.reinstall_plan.image_name = first.name.clone();
                            self.reinstall_plan.image_architecture = first.architecture.clone();
                        }
                        self.reinstall_editions = editions;
                        self.reinstall_info_msg = info;
                    }
                }
                AppEvent::ReinstallStep(p) => {
                    self.reinstall_progress = p.percent;
                    self.reinstall_status = p.status_text;
                    if let Some(l) = p.log_line {
                        self.reinstall_logs.push(l);
                    }
                }
                AppEvent::ReinstallDone { ok, summary } => {
                    self.reinstall_busy = false;
                    self.reinstall_logs.push(summary.clone());
                    self.active_dialog = Some(ActiveDialog::Message {
                        title: if ok {
                            tr(
                                self.lang,
                                "✓ Hoàn tất chuẩn bị Cài Win 1-Click",
                                "✓ 1-Click Windows Install Preparation Complete",
                            )
                            .to_string()
                        } else {
                            tr(
                                self.lang,
                                "❌ Quá trình cài đặt gặp lỗi",
                                "❌ Installation Process Failed",
                            )
                            .to_string()
                        },
                        body: summary,
                        is_error: !ok,
                    });
                }
                AppEvent::MirrorProbed(res) => {
                    self.iso_probe_result = Some(res);
                }
                AppEvent::DownloadProgress(p) => {
                    if let Some(gd) = &mut self.global_dl {
                        if gd.source_page == NavPage::IsoCatalog {
                            gd.percent = Some(p.percent);
                            gd.status_text = p.status_text.clone();
                        }
                    }
                    self.iso_dl_progress = Some(p);
                }
                AppEvent::DownloadFinished(res) => {
                    self.iso_dl_busy = false;
                    self.iso_dl_cancel = None;
                    match res {
                        Ok(path) => {
                            let s = path.to_string_lossy().to_string();
                            self.reinstall_plan.source_image_path = s.clone();
                            if let Some(gd) = &mut self.global_dl {
                                if gd.source_page == NavPage::IsoCatalog {
                                    gd.active = false;
                                    gd.finished = true;
                                    gd.failed = false;
                                    gd.percent = Some(100.0);
                                    gd.status_text = tr(
                                        self.lang,
                                        "✓ Tải hoàn tất!",
                                        "✓ Download complete!",
                                    )
                                    .to_string();
                                }
                            }
                            let body = if self.lang == AppLanguage::En {
                                format!("ISO file downloaded successfully to:\n{}\n\nYou can now switch to '💿 1-Click Win Install' to install!", s)
                            } else {
                                format!("File ISO đã được tải xong tại:\n{}\n\nBạn có thể chuyển ngay sang mục '💿 Cài Win 1-Click' để cài đặt!", s)
                            };
                            self.active_dialog = Some(ActiveDialog::Message {
                                title: tr(self.lang, "✓ Tải ISO Hoàn Tất", "✓ ISO Download Complete")
                                    .to_string(),
                                body,
                                is_error: false,
                            });
                        }
                        Err(e) => {
                            self.iso_dl_progress = None;
                            self.iso_dl_target_id = None;
                            self.iso_dl_target_title = None;
                            if let Some(gd) = &mut self.global_dl {
                                if gd.source_page == NavPage::IsoCatalog {
                                    gd.active = false;
                                    gd.finished = false;
                                    gd.failed = true;
                                    gd.status_text = e.clone();
                                }
                            }
                            self.active_dialog = Some(ActiveDialog::Message {
                                title: tr(
                                    self.lang,
                                    "⚠ Tải ISO không thành công",
                                    "⚠ ISO Download Failed",
                                )
                                .to_string(),
                                body: e,
                                is_error: true,
                            });
                        }
                    }
                }
                AppEvent::DriversScanned(list) => {
                    self.driver_devices = list;
                    self.driver_busy = false;
                }
                AppEvent::MsCatalogSearched(list) => {
                    self.driver_catalog_results = list;
                    self.driver_busy = false;
                }
                AppEvent::DiskSmartScanned(list) => {
                    self.health_disks = list;
                    self.health_busy = false;
                }
                AppEvent::RamModulesScanned(list) => {
                    self.health_ram_modules = list;
                    self.health_busy = false;
                }
                AppEvent::CleanupScanned(list) => {
                    self.health_cleanup_cats = list;
                    self.health_busy = false;
                }
                AppEvent::PartitionsScanned(list) => {
                    if let Some(first) = list.first() {
                        if !list.iter().any(|p| p.drive_letter == self.part_selected_drive) {
                            self.part_selected_drive = first.drive_letter.clone();
                        }
                    }
                    self.partitions = list;
                    self.part_busy = false;
                }
                AppEvent::PrintersScanned(list) => {
                    self.installed_printers = list;
                    self.printer_busy = false;
                }
                AppEvent::UsbDisksScanned(list) => {
                    self.usb_disks = list;
                    self.usb_selected_idx = 0;
                    self.usb_busy = false;
                }
                AppEvent::LicenseScanned(info) => {
                    self.license_info = info;
                    self.license_busy = false;
                }
                AppEvent::OfficeLicenseScanned(rep) => {
                    self.office_report = Some(rep);
                    self.office_busy = false;
                }
                AppEvent::BitLockerScanned(list) => {
                    self.bitlocker_vols = list;
                    self.bitlocker_busy = false;
                }
                AppEvent::BackupCandidatesScanned(list) => {
                    self.backup_candidates = list;
                }
                AppEvent::LogLine { page, line } => {
                    if let Some(gd) = &mut self.global_dl {
                        if gd.active && gd.source_page == page {
                            let trimmed = line.trim();
                            if !trimmed.is_empty() {
                                gd.status_text = trimmed.chars().take(120).collect();
                            }
                        }
                    }
                    self.push_log(page, line);
                }
                AppEvent::TaskFinished { page, ok, message } => {
                    self.set_busy(page, false);
                    if let Some(gd) = &mut self.global_dl {
                        if gd.active && gd.source_page == page {
                            gd.active = false;
                            gd.finished = ok;
                            gd.failed = !ok;
                            gd.percent = if ok { Some(100.0) } else { None };
                            gd.status_text = message.clone();
                        }
                    }
                    self.push_log(page, message.clone());
                    self.active_dialog = Some(ActiveDialog::Message {
                        title: if ok {
                            tr(self.lang, "✓ Hoàn tất tác vụ", "✓ Task Completed").to_string()
                        } else {
                            tr(self.lang, "⚠ Thông báo lỗi", "⚠ Error Notice").to_string()
                        },
                        body: message,
                        is_error: !ok,
                    });
                }
            }
        }
    }

    pub fn palette(&self) -> ThemePalette {
        theme::palette_for(self.theme_mode)
    }

    pub fn save_ui_prefs(&self) {
        let prefs = UiPrefs {
            language: self.lang,
            dark_mode: self.theme_mode == AppThemeMode::Dark,
            dry_run_mode: self.is_dry_run,
        };
        let _ = self.store.save_ui_prefs(&prefs);
    }

    /// Vẽ biểu tượng logo hình học đồng bộ 100% với `app.ico` và `app_avatar.png`.
    fn paint_brand_mark(ui: &mut egui::Ui, p: &ThemePalette) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), egui::Sense::hover());
        let painter = ui.painter();
        let bg = Color32::from_rgb(0x18, 0x18, 0x1B);
        painter.rect_filled(rect, CornerRadius::same(7), bg);
        if p.is_dark {
            painter.rect_stroke(
                rect,
                CornerRadius::same(7),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 70)),
                egui::StrokeKind::Inside,
            );
        }
        let c = rect.center();
        let pts = vec![
            egui::pos2(c.x + 1.5, c.y - 7.5),
            egui::pos2(c.x - 5.0, c.y + 0.5),
            egui::pos2(c.x + 0.0, c.y + 0.5),
            egui::pos2(c.x - 1.5, c.y + 7.5),
            egui::pos2(c.x + 5.0, c.y - 0.5),
            egui::pos2(c.x + 0.0, c.y - 0.5),
        ];
        painter.add(egui::Shape::convex_polygon(pts, Color32::WHITE, Stroke::NONE));
    }

    /// Pill trạng thái tối giản với chấm màu trạng thái `6px` + chữ trung tính sắc nét.
    fn top_bar_dot_chip(
        ui: &mut egui::Ui,
        dot: Color32,
        text: &str,
        p: &ThemePalette,
    ) -> egui::Response {
        let resp = Frame::NONE
            .fill(p.top_bar_pill_bg)
            .stroke(Stroke::new(1.0_f32, p.top_bar_pill_border))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(Margin::symmetric(9, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (dr, _) = ui.allocate_exact_size(Vec2::new(6.0, 6.0), egui::Sense::hover());
                    ui.painter().circle_filled(dr.center(), 3.0, dot);
                    ui.label(
                        RichText::new(text)
                            .color(p.top_bar_pill_fg)
                            .size(11.4),
                    );
                });
            })
            .response;
        resp.interact(egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    /// Nhãn hiển thị trạng thái chỉ đọc (không bấm được), đồng bộ 100% chiều cao `28px` & viền với `DRY-RUN`.
    fn top_bar_status_badge(
        ui: &mut egui::Ui,
        text: &str,
        bg: Color32,
        fg: Color32,
        border: Color32,
    ) {
        ui.add(
            egui::Button::new(RichText::new(text).color(fg).strong().size(11.3))
                .fill(bg)
                .stroke(Stroke::new(1.0_f32, border))
                .corner_radius(CornerRadius::same(7))
                .min_size(Vec2::new(0.0, 28.0))
                .sense(egui::Sense::hover()),
        );
    }

    fn top_bar_status_pill(
        ui: &mut egui::Ui,
        text: &str,
        bg: Color32,
        fg: Color32,
        border: Color32,
    ) -> egui::Response {
        ui.add(
            egui::Button::new(RichText::new(text).color(fg).strong().size(11.3))
                .fill(bg)
                .stroke(Stroke::new(1.0_f32, border))
                .corner_radius(CornerRadius::same(7))
                .min_size(Vec2::new(0.0, 28.0)),
        )
    }

    fn paint_liquid_glass_backdrop(ui: &egui::Ui, p: &ThemePalette) {
        let rect = ui.max_rect();
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(rect.left_top(), p.bg_grad_tl);
        mesh.colored_vertex(rect.right_top(), p.bg_grad_tr);
        mesh.colored_vertex(rect.right_bottom(), p.bg_grad_br);
        mesh.colored_vertex(rect.left_bottom(), p.bg_grad_bl);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        ui.painter().add(egui::Shape::mesh(mesh));
    }

    fn render_top_bar(&mut self, ctx: &egui::Context, p: &ThemePalette) {
        egui::TopBottomPanel::top("top_bar")
            .exact_height(52.0)
            .frame(
                Frame::NONE
                    .fill(p.top_bar_bg)
                    .stroke(Stroke::new(1.0_f32, p.top_bar_border))
                    .inner_margin(Margin::symmetric(16, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    Self::paint_brand_mark(ui, p);
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(&self.branding.app_title)
                            .color(p.top_bar_text)
                            .strong()
                            .size(15.0),
                    );
                    ui.add_space(10.0);

                    let is_en = self.lang == AppLanguage::En;

                    // 1. Hardware summary (chỉ hiển thị status, không bấm được)
                    let hw_text = if self.is_scanning_hw {
                        tr(self.lang, "Đang quét...", "Scanning...").to_string()
                    } else {
                        self.hardware.header_hardware_badge()
                    };
                    Self::top_bar_status_badge(
                        ui,
                        &hw_text,
                        p.badge_blue_bg,
                        p.badge_blue_fg,
                        p.badge_blue_fg,
                    );

                    // 2. TPM
                    let (tpm_bg, tpm_fg) = if self.is_scanning_hw {
                        (p.top_bar_pill_bg, p.top_bar_pill_fg)
                    } else if self.hardware.has_tpm20 {
                        (p.badge_green_bg, p.badge_green_fg)
                    } else {
                        (p.badge_amber_bg, p.badge_amber_fg)
                    };
                    let tpm_txt = if self.is_scanning_hw {
                        "TPM ...".to_string()
                    } else {
                        self.hardware.tpm_short_badge_i18n(is_en)
                    };
                    Self::top_bar_status_badge(ui, &tpm_txt, tpm_bg, tpm_fg, tpm_fg);

                    // 3. BitLocker
                    let (bl_bg, bl_fg) = if !self.hardware.bitlocker_checked {
                        (p.top_bar_pill_bg, p.top_bar_pill_fg)
                    } else if self.hardware.bitlocker_encrypted_count == 0 {
                        (p.badge_green_bg, p.badge_green_fg)
                    } else {
                        (p.badge_red_bg, p.badge_red_fg)
                    };
                    let bl_txt = self.hardware.bitlocker_short_badge_i18n(is_en);
                    Self::top_bar_status_badge(ui, &bl_txt, bl_bg, bl_fg, bl_fg);

                    // 4. Storage driver
                    let (sd_bg, sd_fg) = if self.is_scanning_hw {
                        (p.top_bar_pill_bg, p.top_bar_pill_fg)
                    } else if self.hardware.storage_driver_ok {
                        (p.badge_green_bg, p.badge_green_fg)
                    } else {
                        (p.badge_red_bg, p.badge_red_fg)
                    };
                    let sd_txt = if self.is_scanning_hw {
                        tr(self.lang, "Ổ cứng ...", "Storage ...").to_string()
                    } else {
                        self.hardware.storage_driver_short_badge_i18n(is_en)
                    };
                    Self::top_bar_status_badge(ui, &sd_txt, sd_bg, sd_fg, sd_fg);

                    // 5. Dry-Run / Real Mode toggle
                    let (mode_txt, mode_bg, mode_fg, mode_bd) = if self.is_dry_run {
                        (
                            "DRY-RUN",
                            p.badge_green_bg,
                            p.badge_green_fg,
                            p.badge_green_fg,
                        )
                    } else {
                        (
                            tr(self.lang, "REAL MODE", "REAL MODE"),
                            p.badge_red_bg,
                            p.badge_red_fg,
                            p.badge_red_fg,
                        )
                    };
                    if Self::top_bar_status_pill(ui, mode_txt, mode_bg, mode_fg, mode_bd).clicked() {
                        if self.is_dry_run {
                            self.request_enable_real_mode();
                        } else {
                            self.is_dry_run = true;
                            self.reinstall_plan.is_dry_run = true;
                            self.save_ui_prefs();
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let settings_lbl = tr(self.lang, "Cài Đặt", "Settings");
                        let settings_active = self.current_page == NavPage::Settings;
                        let settings_clicked = if settings_active {
                            components::primary_btn(ui, p, settings_lbl).clicked()
                        } else {
                            Self::top_bar_status_pill(
                                ui,
                                settings_lbl,
                                p.top_bar_pill_bg,
                                p.top_bar_pill_fg,
                                p.top_bar_pill_border,
                            )
                            .clicked()
                        };
                        if settings_clicked {
                            self.current_page = NavPage::Settings;
                        }

                        let lang_lbl = match self.lang {
                            AppLanguage::Vi => "VI",
                            AppLanguage::En => "EN",
                        };
                        if Self::top_bar_status_pill(
                            ui,
                            lang_lbl,
                            p.top_bar_pill_bg,
                            p.top_bar_pill_fg,
                            p.top_bar_pill_border,
                        )
                        .clicked()
                        {
                            self.lang = match self.lang {
                                AppLanguage::Vi => AppLanguage::En,
                                AppLanguage::En => AppLanguage::Vi,
                            };
                            self.save_ui_prefs();
                        }

                        let theme_lbl = match self.theme_mode {
                            AppThemeMode::Dark => tr(self.lang, "Sáng", "Light"),
                            AppThemeMode::Light => tr(self.lang, "Tối", "Dark"),
                        };
                        if Self::top_bar_status_pill(
                            ui,
                            theme_lbl,
                            p.top_bar_pill_bg,
                            p.top_bar_pill_fg,
                            p.top_bar_pill_border,
                        )
                        .clicked()
                        {
                            self.theme_mode = match self.theme_mode {
                                AppThemeMode::Dark => AppThemeMode::Light,
                                AppThemeMode::Light => AppThemeMode::Dark,
                            };
                            self.save_ui_prefs();
                        }
                    });
                });
            });
    }

    fn render_download_bar(&mut self, ctx: &egui::Context, p: &ThemePalette) {
        let Some(gd) = self.global_dl.clone() else {
            return;
        };
        let lang = self.lang;
        let mut dismiss = false;
        let mut cancel_iso = false;
        let mut jump_to: Option<NavPage> = None;

        let (bar_bg, accent_col) = if gd.failed {
            (
                if p.is_dark {
                    Color32::from_rgb(0x2A, 0x14, 0x18)
                } else {
                    Color32::from_rgb(0xFE, 0xF2, 0xF2)
                },
                p.danger_bg,
            )
        } else if gd.finished {
            (
                if p.is_dark {
                    Color32::from_rgb(0x0D, 0x26, 0x1E)
                } else {
                    Color32::from_rgb(0xEC, 0xFD, 0xF5)
                },
                p.badge_green_fg,
            )
        } else {
            (
                if p.is_dark {
                    Color32::from_rgb(0x0F, 0x1D, 0x33)
                } else {
                    Color32::from_rgb(0xEF, 0xF6, 0xFF)
                },
                p.accent_cyan,
            )
        };

        egui::TopBottomPanel::top("global_download_bar")
            .exact_height(38.0)
            .frame(
                Frame::NONE
                    .fill(bar_bg)
                    .stroke(Stroke::new(1.0_f32, p.card_border))
                    .inner_margin(Margin::symmetric(16, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if gd.active {
                        ui.spinner();
                    } else if gd.finished {
                        ui.label(RichText::new("✓").color(accent_col).strong().size(14.0));
                    } else {
                        ui.label(RichText::new("⚠").color(accent_col).strong().size(14.0));
                    }

                    let short_title: String = if gd.title.chars().count() > 42 {
                        format!("{}...", gd.title.chars().take(39).collect::<String>())
                    } else {
                        gd.title.clone()
                    };
                    let title_lbl = ui.add(
                        egui::Label::new(
                            RichText::new(format!("⬇ {}", short_title))
                                .color(p.text_primary)
                                .strong()
                                .size(12.2),
                        )
                        .sense(egui::Sense::click()),
                    );
                    if title_lbl.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        jump_to = Some(gd.source_page);
                    }

                    ui.add_space(6.0);
                    let bar = match gd.percent {
                        Some(pct) => egui::ProgressBar::new((pct / 100.0).clamp(0.0, 1.0))
                            .desired_width(210.0)
                            .show_percentage()
                            .animate(gd.active),
                        None => egui::ProgressBar::new(if gd.finished { 1.0 } else { 0.35 })
                            .desired_width(180.0)
                            .animate(gd.active),
                    };
                    ui.add(bar);

                    ui.add_space(6.0);
                    let short_status: String = if gd.status_text.chars().count() > 75 {
                        format!("{}...", gd.status_text.chars().take(72).collect::<String>())
                    } else {
                        gd.status_text.clone()
                    };
                    ui.label(
                        RichText::new(short_status)
                            .color(accent_col)
                            .size(11.6),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !gd.active {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("✕").color(p.text_muted).strong().size(12.0),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .corner_radius(CornerRadius::same(5)),
                                )
                                .on_hover_text(tr(lang, "Đóng thanh tiến trình", "Dismiss"))
                                .clicked()
                            {
                                dismiss = true;
                            }
                        }
                        if gd.active && gd.source_page == NavPage::IsoCatalog {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(tr(lang, "⏹ Hủy", "⏹ Cancel"))
                                            .color(p.danger_fg)
                                            .strong()
                                            .size(11.2),
                                    )
                                    .fill(p.danger_bg)
                                    .corner_radius(CornerRadius::same(6))
                                    .min_size(Vec2::new(0.0, 24.0)),
                                )
                                .clicked()
                            {
                                cancel_iso = true;
                            }
                        }
                        if self.current_page != gd.source_page {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(tr(lang, "↗ Xem", "↗ Open"))
                                            .color(p.secondary_fg)
                                            .strong()
                                            .size(11.2),
                                    )
                                    .fill(p.secondary_bg)
                                    .stroke(Stroke::new(1.0_f32, p.secondary_border))
                                    .corner_radius(CornerRadius::same(6))
                                    .min_size(Vec2::new(0.0, 24.0)),
                                )
                                .clicked()
                            {
                                jump_to = Some(gd.source_page);
                            }
                        }
                    });
                });
            });

        if cancel_iso {
            if let Some(flag) = &self.iso_dl_cancel {
                flag.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
        if let Some(page) = jump_to {
            self.current_page = page;
        }
        if dismiss {
            self.global_dl = None;
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context, p: &ThemePalette) {
        egui::SidePanel::left("sidebar")
            .exact_width(240.0)
            .resizable(false)
            .frame(
                Frame::NONE
                    .fill(p.sidebar_bg)
                    .stroke(Stroke::new(1.0_f32, p.sidebar_border)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    // Ô tìm nhanh chức năng ngay đầu Sidebar giúp truy cập cực nhanh
                    Frame::NONE
                        .inner_margin(Margin { left: 12, right: 12, top: 12, bottom: 4 })
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.sidebar_search)
                                    .hint_text(tr(
                                        self.lang,
                                        "Tìm chức năng...",
                                        "Search tools...",
                                    ))
                                    .desired_width(ui.available_width()),
                            );
                        });

                    let q = self.sidebar_search.trim().to_ascii_lowercase();
                    let scroll_h = (ui.available_height() - 60.0).max(200.0);
                    egui::ScrollArea::vertical()
                        .id_salt("sidebar_scroll")
                        .auto_shrink([false, false])
                        .max_height(scroll_h)
                        .show(ui, |ui| {
                            Frame::NONE.inner_margin(Margin::symmetric(12, 6)).show(ui, |ui| {
                                let lang = self.lang;

                                // Nút Tổng Quan ghim trên cùng (tối giản, không dùng emoji màu rối mắt)
                                let home_lbl = tr(lang, "Tổng Quan", "Overview");
                                if q.is_empty() || home_lbl.to_ascii_lowercase().contains(&q) {
                                    self.sidebar_button(ui, p, NavPage::Home, home_lbl);
                                    ui.add_space(4.0);
                                }

                                let sections: &[(&str, &str, &[(NavPage, &str, &str)])] = &[
                                    (
                                        "CÀI ĐẶT & TRIỂN KHAI",
                                        "DEPLOYMENT",
                                        &[
                                            (NavPage::Reinstall, "Cài Win 1-Click", "1-Click Reinstall"),
                                            (NavPage::IsoCatalog, "Kho ISO & Dán Link", "ISO Catalog & Links"),
                                            (NavPage::OptimizerSoftware, "Tối Ưu & Phần Mềm", "Optimizer & Software"),
                                            (NavPage::OfficeToolkit, "Cài & Sửa Lỗi Office", "Office Toolkit"),
                                            (NavPage::CustomIso, "Custom ISO Builder", "Custom ISO Builder"),
                                        ],
                                    ),
                                    (
                                        "PHẦN CỨNG & Ổ ĐĨA",
                                        "HARDWARE & DISK",
                                        &[
                                            (NavPage::DriverManager, "Quét & Cài Driver", "Driver Manager"),
                                            (NavPage::HardwareHealth, "Ổ Cứng · RAM & Dọn Rác", "Disk · RAM & Cleanup"),
                                            (NavPage::PartitionManager, "Chia Ổ & Phân Vùng", "Partition Manager"),
                                            (NavPage::UsbBoot, "Tạo USB Boot", "USB Boot Creator"),
                                            (NavPage::BitLocker, "Quản Lý BitLocker", "BitLocker Manager"),
                                        ],
                                    ),
                                    (
                                        "SỬA LỖI & BẢO TRÌ",
                                        "REPAIR & SUPPORT",
                                        &[
                                            (NavPage::WindowsRepair, "Sửa Lỗi Windows (24)", "Windows Repair (24)"),
                                            (NavPage::BackupRestore, "Sao Lưu & Phục Hồi", "Backup & Restore"),
                                            (NavPage::PrinterToolkit, "Máy In & Share LAN", "Printer & LAN Share"),
                                            (NavPage::LicenseClean, "Gỡ Crack & Bản Quyền", "License & KMS Clean"),
                                        ],
                                    ),
                                ];

                                for &(sec_vi, sec_en, items) in sections {
                                    let matches: Vec<(NavPage, &str)> = items
                                        .iter()
                                        .map(|&(pg, vi, en)| (pg, tr(lang, vi, en)))
                                        .filter(|&(_, lbl)| {
                                            q.is_empty() || lbl.to_ascii_lowercase().contains(&q)
                                        })
                                        .collect();
                                    if matches.is_empty() {
                                        continue;
                                    }
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(tr(lang, sec_vi, sec_en))
                                            .color(p.sidebar_section)
                                            .strong()
                                            .size(10.0),
                                    );
                                    ui.add_space(3.0);
                                    for (page, label) in matches {
                                        self.sidebar_button(ui, p, page, label);
                                    }
                                }
                            });
                        });

                    // Bottom Admin Status Bar
                    Frame::NONE
                        .fill(p.sidebar_footer_bg)
                        .stroke(Stroke::new(1.0_f32, p.sidebar_border))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let (txt, bg, fg) = if self.hardware.is_administrator {
                                (
                                    tr(self.lang, "✓ Quyền Admin: Đã cấp", "✓ Admin Rights: Granted"),
                                    p.badge_green_bg,
                                    p.badge_green_fg,
                                )
                            } else {
                                (
                                    tr(self.lang, "⚡ Chạy quyền Administrator", "⚡ Run as Administrator"),
                                    p.badge_amber_bg,
                                    p.badge_amber_fg,
                                )
                            };
                            let btn = egui::Button::new(RichText::new(txt).color(fg).strong().size(11.5))
                                .fill(bg)
                                .stroke(Stroke::new(1.0_f32, fg))
                                .corner_radius(CornerRadius::same(11))
                                .min_size(Vec2::new(ui.available_width(), 34.0));
                            if ui.add(btn).clicked() && !self.hardware.is_administrator {
                                let _ = self.store.save_optimizer_options(&self.optimizer_options);
                                let _ = self.store.save_software_catalog(&self.software_catalog);
                                if win32_native::relaunch_as_administrator() {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            }
                        });
                });
            });
    }

    fn sidebar_button(&mut self, ui: &mut egui::Ui, p: &ThemePalette, page: NavPage, label: &str) {
        let active = self.current_page == page;
        let bg = if active { p.sidebar_active_bg } else { Color32::TRANSPARENT };
        let fg = if active { p.sidebar_active_text } else { p.sidebar_text };

        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), egui::Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let painter = ui.painter();

        // Hiệu ứng chuyển mượt cho trạng thái hover / active trên Sidebar
        let hover_t = ui.ctx().animate_bool_responsive(resp.id.with("hov"), resp.hovered() && !active);
        let active_t = ui.ctx().animate_bool_responsive(resp.id.with("act"), active);

        if active_t > 0.01 {
            let fill = Color32::from_rgba_unmultiplied(
                bg.r(),
                bg.g(),
                bg.b(),
                ((bg.a() as f32) * active_t) as u8,
            );
            painter.rect_filled(rect, CornerRadius::same(8), fill);
            let bar_h = (rect.height() - 14.0) * active_t;
            let bar = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 3.5, rect.center().y),
                Vec2::new(3.0, bar_h.max(2.0)),
            );
            painter.rect_filled(bar, CornerRadius::same(2), p.sidebar_active_border);
        } else if hover_t > 0.01 {
            let hb = p.card_hover_bg;
            let fill = Color32::from_rgba_unmultiplied(
                hb.r(),
                hb.g(),
                hb.b(),
                ((hb.a() as f32) * hover_t * 0.85) as u8,
            );
            painter.rect_filled(rect, CornerRadius::same(8), fill);
        }

        let text_pos = egui::pos2(rect.left() + 14.0, rect.center().y);
        let font = egui::FontId::proportional(12.6);
        painter.text(
            text_pos,
            egui::Align2::LEFT_CENTER,
            label,
            font,
            if active || resp.hovered() { p.text_primary } else { fg },
        );

        if resp.clicked() {
            self.current_page = page;
        }
        ui.add_space(1.0);
    }
}

impl eframe::App for AllTechnicianApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events();

        let p = self.palette();
        theme::apply_egui_theme(ctx, p);

        self.render_top_bar(ctx, &p);
        self.render_download_bar(ctx, &p);
        self.render_sidebar(ctx, &p);

        // Kích hoạt hiệu ứng chuyển trang mượt (180ms cubic ease-out fade + glide nhẹ 8px)
        if self.page_transition_from != self.current_page {
            self.page_transition_from = self.current_page;
            self.page_transition_start = Some(std::time::Instant::now());
        }
        let (page_alpha, page_y_offset) = if let Some(started) = self.page_transition_start {
            let duration = 0.18_f32;
            let raw = (started.elapsed().as_secs_f32() / duration).clamp(0.0, 1.0);
            if raw < 1.0 {
                ctx.request_repaint();
                let ease = 1.0 - (1.0 - raw).powi(3);
                (ease, (1.0 - ease) * 8.0)
            } else {
                self.page_transition_start = None;
                (1.0, 0.0)
            }
        } else {
            (1.0, 0.0)
        };

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(p.page_bg).inner_margin(Margin::same(18)))
            .show(ctx, |ui| {
                Self::paint_liquid_glass_backdrop(ui, &p);
                if page_alpha < 0.999 {
                    ui.multiply_opacity(page_alpha);
                }
                if page_y_offset > 0.15 {
                    ui.add_space(page_y_offset);
                }
                views::render_current_view(self, ui, ctx, &p);
            });

        // Render modal dialog nếu đang mở
        if let Some(mut dlg) = self.active_dialog.take() {
            match dialogs::show_dialog(ctx, &p, self.lang, &mut dlg) {
                DialogAction::None => {
                    self.active_dialog = Some(dlg);
                }
                DialogAction::Close => {}
                DialogAction::Confirmed(act) => match act {
                    ConfirmAction::EnableRealMode => {
                        self.is_dry_run = false;
                        self.reinstall_plan.is_dry_run = false;
                        self.save_ui_prefs();
                    }
                    ConfirmAction::RunReinstallRealMode => {
                        if !self.reinstall_busy {
                            self.reinstall_plan.is_dry_run = false;
                            self.reinstall_busy = true;
                            self.reinstall_progress = 0.0;
                            self.reinstall_logs.clear();
                            let mut plan = self.reinstall_plan.clone();
                            let opt = self.optimizer_options.clone();
                            let apps_list = self.software_catalog.clone();
                            let base_dir = self.store.base_dir().to_path_buf();
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_p = tx.clone();
                                let ctx_p = ctx_c.clone();
                                let (ok, _dir, summary) =
                                    crate::services::reinstall_engine::execute_reinstall(
                                        &mut plan,
                                        &opt,
                                        &apps_list,
                                        &base_dir,
                                        move |prog| {
                                            let _ = tx_p.send(AppEvent::ReinstallStep(prog));
                                            ctx_p.request_repaint();
                                        },
                                    )
                                    .await;
                                let _ = tx.send(AppEvent::ReinstallDone { ok, summary });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                    ConfirmAction::RunOptimizer => {
                        if !self.sw_busy {
                            let _ = self.store.save_optimizer_options(&self.optimizer_options);
                            let script =
                                crate::services::optimizer::generate_optimizer_script(&self.optimizer_options);
                            let ok_msg = tr(
                                self.lang,
                                "✓ Đã áp dụng toàn bộ tinh chỉnh Windows Optimizer!",
                                "✓ Applied all selected Windows Optimizer tweaks!",
                            )
                            .to_string();
                            self.sw_busy = true;
                            self.sw_logs.clear();
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let r = crate::services::process_runner::run_powershell(
                                    &script,
                                    move |l| {
                                        let _ = tx_l.send(AppEvent::LogLine {
                                            page: NavPage::OptimizerSoftware,
                                            line: l,
                                        });
                                        ctx_l.request_repaint();
                                    },
                                    std::time::Duration::from_secs(1800),
                                )
                                .await;
                                let ok = r.success();
                                let msg = if ok {
                                    ok_msg
                                } else {
                                    format!("ExitCode {}: {}", r.exit_code, r.stderr)
                                };
                                let _ = tx.send(AppEvent::TaskFinished {
                                    page: NavPage::OptimizerSoftware,
                                    ok,
                                    message: msg,
                                });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                    ConfirmAction::SplitPartition {
                        drive_letter,
                        split_gb,
                        label,
                    } => {
                        if !self.part_busy {
                            self.part_busy = true;
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let (ok, _created, msg) =
                                    crate::services::partition_manager::split_partition(
                                        &drive_letter,
                                        split_gb,
                                        &label,
                                        move |l| {
                                            let _ = tx_l.send(AppEvent::LogLine {
                                                page: NavPage::PartitionManager,
                                                line: l,
                                            });
                                            ctx_l.request_repaint();
                                        },
                                    )
                                    .await;
                                let _ = tx.send(AppEvent::TaskFinished {
                                    page: NavPage::PartitionManager,
                                    ok,
                                    message: msg,
                                });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                    ConfirmAction::DeletePartition {
                        drive_letter,
                        auto_merge,
                    } => {
                        if !self.part_busy {
                            self.part_busy = true;
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let (ok, msg) =
                                    crate::services::partition_manager::delete_partition(
                                        &drive_letter,
                                        auto_merge,
                                        move |l| {
                                            let _ = tx_l.send(AppEvent::LogLine {
                                                page: NavPage::PartitionManager,
                                                line: l,
                                            });
                                            ctx_l.request_repaint();
                                        },
                                    )
                                    .await;
                                let _ = tx.send(AppEvent::TaskFinished {
                                    page: NavPage::PartitionManager,
                                    ok,
                                    message: msg,
                                });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                    ConfirmAction::CreateWindowsUsb {
                        disk_number,
                        iso_path,
                        use_fat32_gpt,
                    } => {
                        if !self.usb_busy {
                            self.usb_busy = true;
                            self.usb_logs.clear();
                            let iso = PathBuf::from(iso_path);
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let (ok, msg) =
                                    crate::services::usb_boot::create_windows_boot_usb(
                                        disk_number,
                                        &iso,
                                        use_fat32_gpt,
                                        move |l| {
                                            let _ = tx_l.send(AppEvent::LogLine {
                                                page: NavPage::UsbBoot,
                                                line: l,
                                            });
                                            ctx_l.request_repaint();
                                        },
                                    )
                                    .await;
                                let _ = tx.send(AppEvent::TaskFinished {
                                    page: NavPage::UsbBoot,
                                    ok,
                                    message: msg,
                                });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                    ConfirmAction::CreateDualWinPeUsb {
                        disk_number,
                        pe_iso,
                        win_iso,
                    } => {
                        if !self.usb_busy {
                            self.usb_busy = true;
                            self.usb_logs.clear();
                            let pe = PathBuf::from(pe_iso);
                            let win = if win_iso.trim().is_empty() {
                                None
                            } else {
                                Some(PathBuf::from(win_iso))
                            };
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let (ok, msg) =
                                    crate::services::usb_boot::create_dual_partition_winpe_usb(
                                        disk_number,
                                        &pe,
                                        win.as_deref(),
                                        move |l| {
                                            let _ = tx_l.send(AppEvent::LogLine {
                                                page: NavPage::UsbBoot,
                                                line: l,
                                            });
                                            ctx_l.request_repaint();
                                        },
                                    )
                                    .await;
                                let _ = tx.send(AppEvent::TaskFinished {
                                    page: NavPage::UsbBoot,
                                    ok,
                                    message: msg,
                                });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                    ConfirmAction::CleanKmsAndCrack => {
                        if !self.license_busy {
                            self.license_busy = true;
                            self.license_logs.clear();
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let (ok, msg) =
                                    crate::services::license_cleaner::clean_kms_and_crack_traces(
                                        move |l| {
                                            let _ = tx_l.send(AppEvent::LogLine {
                                                page: NavPage::LicenseClean,
                                                line: l,
                                            });
                                            ctx_l.request_repaint();
                                        },
                                    )
                                    .await;
                                let _ = tx.send(AppEvent::TaskFinished {
                                    page: NavPage::LicenseClean,
                                    ok,
                                    message: msg,
                                });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                    ConfirmAction::EnableBitLocker { drive_letter } => {
                        if !self.bitlocker_busy {
                            self.bitlocker_busy = true;
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let (ok, msg) = crate::services::bitlocker::enable_bitlocker(
                                    &drive_letter,
                                    move |l| {
                                        let _ = tx_l.send(AppEvent::LogLine {
                                            page: NavPage::BitLocker,
                                            line: l,
                                        });
                                        ctx_l.request_repaint();
                                    },
                                )
                                .await;
                                let _ = tx.send(AppEvent::TaskFinished {
                                    page: NavPage::BitLocker,
                                    ok,
                                    message: msg,
                                });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                    ConfirmAction::DisableBitLocker { drive_letter } => {
                        if !self.bitlocker_busy {
                            self.bitlocker_busy = true;
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let (ok, msg) = crate::services::bitlocker::disable_bitlocker(
                                    &drive_letter,
                                    move |l| {
                                        let _ = tx_l.send(AppEvent::LogLine {
                                            page: NavPage::BitLocker,
                                            line: l,
                                        });
                                        ctx_l.request_repaint();
                                    },
                                )
                                .await;
                                let _ = tx.send(AppEvent::TaskFinished {
                                    page: NavPage::BitLocker,
                                    ok,
                                    message: msg,
                                });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                    ConfirmAction::RunWindowsRepair { key, title } => {
                        if !self.repair_busy {
                            self.repair_busy = true;
                            self.repair_logs.push(format!("=== {} ===", title));
                            let tx = self.tx.clone();
                            let ctx_c = ctx.clone();
                            self.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let (ok, msg) =
                                    crate::services::windows_repair::run_repair_task(key, move |l| {
                                        let _ = tx_l.send(AppEvent::LogLine {
                                            page: NavPage::WindowsRepair,
                                            line: l,
                                        });
                                        ctx_l.request_repaint();
                                    })
                                    .await;
                                let _ = tx.send(AppEvent::TaskFinished {
                                    page: NavPage::WindowsRepair,
                                    ok,
                                    message: msg,
                                });
                                ctx_c.request_repaint();
                            });
                        }
                    }
                },
                DialogAction::ApplyWin11Bypass(bypass) => {
                    self.reinstall_plan.bypass_win11_requirements = bypass;
                }
                DialogAction::SaveLanCred(srv, user, pass) => {
                    let tx = self.tx.clone();
                    let ctx_c = ctx.clone();
                    self.printer_busy = true;
                    self.rt.spawn(async move {
                        let tx_l = tx.clone();
                        let c_l = ctx_c.clone();
                        let (ok, msg) = printer_toolkit::save_lan_credential(&srv, &user, &pass, move |l| {
                            let _ = tx_l.send(AppEvent::LogLine { page: NavPage::PrinterToolkit, line: l });
                            c_l.request_repaint();
                        })
                        .await;
                        let _ = tx.send(AppEvent::TaskFinished { page: NavPage::PrinterToolkit, ok, message: msg });
                        ctx_c.request_repaint();
                    });
                }
                DialogAction::CreateLocalPort(unc) => {
                    let tx = self.tx.clone();
                    let ctx_c = ctx.clone();
                    self.printer_busy = true;
                    self.rt.spawn(async move {
                        let tx_l = tx.clone();
                        let c_l = ctx_c.clone();
                        let (ok, msg) = printer_toolkit::create_local_port(&unc, move |l| {
                            let _ = tx_l.send(AppEvent::LogLine { page: NavPage::PrinterToolkit, line: l });
                            c_l.request_repaint();
                        })
                        .await;
                        let _ = tx.send(AppEvent::TaskFinished { page: NavPage::PrinterToolkit, ok, message: msg });
                        ctx_c.request_repaint();
                    });
                }
            }
        }
    }
}
