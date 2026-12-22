pub mod backup_restore;
pub mod bitlocker;
pub mod custom_iso;
pub mod driver_manager;
pub mod hardware_health;
pub mod home;
pub mod iso_catalog;
pub mod license_clean;
pub mod office_toolkit;
pub mod optimizer_software;
pub mod partition_manager;
pub mod printer_toolkit;
pub mod reinstall;
pub mod settings;
pub mod usb_boot;
pub mod windows_repair;

use egui::{Context, Ui};

use crate::app::{AllTechnicianApp, NavPage};
use crate::ui::theme::ThemePalette;

pub fn render_current_view(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    match app.current_page {
        NavPage::Home => home::render(app, ui, ctx, p),
        NavPage::Reinstall => reinstall::render(app, ui, ctx, p),
        NavPage::IsoCatalog => iso_catalog::render(app, ui, ctx, p),
        NavPage::OptimizerSoftware => optimizer_software::render(app, ui, ctx, p),
        NavPage::OfficeToolkit => office_toolkit::render(app, ui, ctx, p),
        NavPage::CustomIso => custom_iso::render(app, ui, ctx, p),
        NavPage::DriverManager => driver_manager::render(app, ui, ctx, p),
        NavPage::HardwareHealth => hardware_health::render(app, ui, ctx, p),
        NavPage::WindowsRepair => windows_repair::render(app, ui, ctx, p),
        NavPage::BackupRestore => backup_restore::render(app, ui, ctx, p),
        NavPage::PartitionManager => partition_manager::render(app, ui, ctx, p),
        NavPage::PrinterToolkit => printer_toolkit::render(app, ui, ctx, p),
        NavPage::UsbBoot => usb_boot::render(app, ui, ctx, p),
        NavPage::LicenseClean => license_clean::render(app, ui, ctx, p),
        NavPage::BitLocker => bitlocker::render(app, ui, ctx, p),
        NavPage::Settings => settings::render(app, ui, ctx, p),
    }
}
