//! Màn hình 1: Trang Chủ Tối Giản Hiện Đại (Modern Minimalist Dashboard — Linear / macOS style).

use egui::{Color32, Context, CornerRadius, Frame, Margin, RichText, Stroke, Ui, Vec2};

use crate::app::{AllTechnicianApp, NavPage};
use crate::ui::components;
use crate::ui::i18n::{tr, AppLanguage};
use crate::ui::theme::ThemePalette;

struct ToolCardDef<'a> {
    page: NavPage,
    group: usize, // 1 = Deployment, 2 = Hardware & Disk, 3 = Repair & Support
    code: &'a str,
    title: &'a str,
    desc: &'a str,
    tint_bg: Color32,
    tint_fg: Color32,
}

pub fn render(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    let is_en = lang == AppLanguage::En;
    let mut nav_target: Option<NavPage> = None;

    egui::ScrollArea::vertical()
        .id_salt("home_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // 1. Minimalist Header (clean typography, zero emoji clutter)
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "Tổng Quan Hệ Thống", "System Overview"))
                            .color(p.text_primary)
                            .strong()
                            .size(22.0),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!(
                            "{}  ·  {}",
                            app.hardware.os_full_display(),
                            app.hardware.cpu_name
                        ))
                        .color(p.text_muted)
                        .size(12.4),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if components::secondary_btn(ui, p, tr(lang, "Quét lại", "Rescan")).clicked() {
                        app.trigger_hardware_scan(ctx.clone());
                    }
                    if components::secondary_btn(ui, p, tr(lang, "Kho ISO", "ISO Catalog")).clicked() {
                        nav_target = Some(NavPage::IsoCatalog);
                    }
                    if components::primary_btn(ui, p, tr(lang, "Cài Win 1-Click", "1-Click Reinstall")).clicked() {
                        nav_target = Some(NavPage::Reinstall);
                    }
                });
            });

            ui.add_space(14.0);

            // 2. 4 Clean Minimalist Metric Tiles (chấm trạng thái + số liệu rõ ràng)
            let opt_cnt = app.optimizer_options.count_enabled();
            let sw_cnt = app.software_catalog.iter().filter(|s| s.is_selected).count();
            let metrics = [
                (
                    p.accent_cyan,
                    tr(lang, "CHUẨN BOOT", "BOOT MODE"),
                    app.hardware.firmware_summary(),
                    app.hardware.drives_summary_i18n(is_en),
                ),
                (
                    if app.hardware.has_tpm20 { p.badge_green_fg } else { p.badge_amber_fg },
                    tr(lang, "BỘ NHỚ & TPM", "MEMORY & TPM"),
                    format!("{:.1} GB RAM", app.hardware.total_ram_gb),
                    app.hardware.tpm_short_badge_i18n(is_en),
                ),
                (
                    if app.hardware.bitlocker_encrypted_count == 0 && app.hardware.storage_driver_ok {
                        p.badge_green_fg
                    } else {
                        p.badge_amber_fg
                    },
                    tr(lang, "BITLOCKER & Ổ CỨNG", "BITLOCKER & STORAGE"),
                    app.hardware.bitlocker_short_badge_i18n(is_en),
                    app.hardware.storage_driver_short_badge_i18n(is_en),
                ),
                (
                    if app.is_dry_run { p.badge_green_fg } else { p.badge_red_fg },
                    tr(lang, "CHẾ ĐỘ & HỒ SƠ", "MODE & PROFILE"),
                    if app.is_dry_run {
                        "DRY-RUN".to_string()
                    } else {
                        "REAL MODE".to_string()
                    },
                    if is_en {
                        format!("{} tweaks · {} apps", opt_cnt, sw_cnt)
                    } else {
                        format!("{} tối ưu · {} phần mềm", opt_cnt, sw_cnt)
                    },
                ),
            ];
            components::equal_grid_row(ui, 4, 12.0, |i, ui| {
                let (dot, lbl, val, sub) = &metrics[i];
                components::uniform_card(ui, p, 84.0, |ui| {
                    ui.horizontal(|ui| {
                        let (dr, _) = ui.allocate_exact_size(Vec2::new(7.0, 7.0), egui::Sense::hover());
                        ui.painter().circle_filled(dr.center(), 3.2, *dot);
                        ui.label(RichText::new(*lbl).color(p.text_muted).strong().size(10.4));
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(val)
                            .color(p.text_primary)
                            .strong()
                            .size(14.5),
                    );
                    ui.add_space(2.0);
                    ui.add(
                        egui::Label::new(RichText::new(sub).color(p.text_muted).size(11.3)).wrap(),
                    );
                });
            });

            ui.add_space(18.0);

            // 3. Minimalist Segmented Category Switcher
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr(lang, "Công Cụ Kỹ Thuật", "Technician Tools"))
                        .color(p.text_primary)
                        .strong()
                        .size(15.0),
                );
                ui.add_space(12.0);
                let tabs = [
                    (0usize, tr(lang, "Tất cả", "All")),
                    (1usize, tr(lang, "Cài Đặt & Triển Khai", "Deployment")),
                    (2usize, tr(lang, "Phần Cứng & Ổ Đĩa", "Hardware & Disk")),
                    (3usize, tr(lang, "Sửa Lỗi & Bảo Trì", "Repair & Support")),
                ];
                Frame::NONE
                    .fill(p.input_bg)
                    .stroke(Stroke::new(1.0_f32, p.card_border))
                    .corner_radius(CornerRadius::same(9))
                    .inner_margin(Margin::same(3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            for (idx, lbl) in tabs {
                                let active = app.home_tab == idx;
                                let btn = egui::Button::new(
                                    RichText::new(lbl)
                                        .color(if active { p.primary_fg } else { p.text_muted })
                                        .strong()
                                        .size(11.6),
                                )
                                .fill(if active { p.primary_bg } else { Color32::TRANSPARENT })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(7))
                                .min_size(Vec2::new(0.0, 26.0));
                                if ui.add(btn).clicked() {
                                    app.home_tab = idx;
                                }
                            }
                        });
                    });
            });

            ui.add_space(12.0);

            // 4. Airy 3-column Minimalist Tool Cards (clean vector monogram badge + crisp text)
            let all_tools = vec![
                ToolCardDef {
                    page: NavPage::Reinstall,
                    group: 1,
                    code: "OS",
                    title: tr(lang, "Cài Win 1-Click", "1-Click Reinstall"),
                    desc: tr(lang, "Bung ISO trực tiếp từ ổ cứng, Bypass TPM 2.0", "Deploy ISO from disk with TPM 2.0 bypass"),
                    tint_bg: p.badge_blue_bg,
                    tint_fg: p.badge_blue_fg,
                },
                ToolCardDef {
                    page: NavPage::IsoCatalog,
                    group: 1,
                    code: "ISO",
                    title: tr(lang, "Kho ISO & Dán Link", "ISO Catalog & Links"),
                    desc: tr(lang, "19 bộ cài Windows & tải 8 luồng tốc độ cao", "19 Windows images with 8-thread downloader"),
                    tint_bg: p.badge_blue_bg,
                    tint_fg: p.badge_blue_fg,
                },
                ToolCardDef {
                    page: NavPage::OptimizerSoftware,
                    group: 1,
                    code: "OPT",
                    title: tr(lang, "Tối Ưu & Phần Mềm", "Optimizer & Software"),
                    desc: tr(lang, "19 tinh chỉnh mượt máy & 44 phần mềm tự động", "19 Windows tweaks & 44 batch apps"),
                    tint_bg: p.badge_blue_bg,
                    tint_fg: p.badge_blue_fg,
                },
                ToolCardDef {
                    page: NavPage::OfficeToolkit,
                    group: 1,
                    code: "O365",
                    title: tr(lang, "Cài & Sửa Lỗi Office", "Office Toolkit"),
                    desc: tr(lang, "Tải Office 2019–2024/365 chính chủ MS CDN", "Official MS CDN Office ODT & repair"),
                    tint_bg: p.badge_blue_bg,
                    tint_fg: p.badge_blue_fg,
                },
                ToolCardDef {
                    page: NavPage::CustomIso,
                    group: 1,
                    code: "PKG",
                    title: tr(lang, "Custom ISO Builder", "Custom ISO Builder"),
                    desc: tr(lang, "Nhúng Driver, Unattend & đóng gói ISO thuần Rust", "Embed drivers/scripts & pack bootable ISO"),
                    tint_bg: p.badge_blue_bg,
                    tint_fg: p.badge_blue_fg,
                },
                ToolCardDef {
                    page: NavPage::DriverManager,
                    group: 2,
                    code: "DRV",
                    title: tr(lang, "Quét & Cài Driver", "Driver Manager"),
                    desc: tr(lang, "Quét PnP thiếu driver, Backup INF & MS Catalog", "Scan missing PnP drivers, backup & catalog"),
                    tint_bg: p.badge_green_bg,
                    tint_fg: p.badge_green_fg,
                },
                ToolCardDef {
                    page: NavPage::HardwareHealth,
                    group: 2,
                    code: "RAM",
                    title: tr(lang, "Ổ Cứng · RAM & Dọn Rác", "Disk · RAM & Cleanup"),
                    desc: tr(lang, "SMART ổ cứng, xả RAM Win32, Test RAM & dọn rác", "Disk SMART, RAM purge/test & 7-group cleanup"),
                    tint_bg: p.badge_green_bg,
                    tint_fg: p.badge_green_fg,
                },
                ToolCardDef {
                    page: NavPage::PartitionManager,
                    group: 2,
                    code: "DSK",
                    title: tr(lang, "Chia Ổ & Phân Vùng", "Partition Manager"),
                    desc: tr(lang, "Tách ổ C: an toàn, gộp vùng trống & xóa ổ dữ liệu", "Safely split C:, extend & manage volumes"),
                    tint_bg: p.badge_green_bg,
                    tint_fg: p.badge_green_fg,
                },
                ToolCardDef {
                    page: NavPage::UsbBoot,
                    group: 2,
                    code: "USB",
                    title: tr(lang, "Tạo USB Boot", "USB Boot Creator"),
                    desc: tr(lang, "USB Windows GPT/FAT32 & WinPE 2 phân vùng ẩn", "Windows USB (auto-split) & dual WinPE"),
                    tint_bg: p.badge_green_bg,
                    tint_fg: p.badge_green_fg,
                },
                ToolCardDef {
                    page: NavPage::BitLocker,
                    group: 2,
                    code: "BIT",
                    title: tr(lang, "Quản Lý BitLocker", "BitLocker Manager"),
                    desc: tr(lang, "Kiểm tra, bật/tắt mã hóa & xuất Recovery Key", "Inspect, enable/decrypt & export Recovery Key"),
                    tint_bg: p.badge_green_bg,
                    tint_fg: p.badge_green_fg,
                },
                ToolCardDef {
                    page: NavPage::WindowsRepair,
                    group: 3,
                    code: "FIX",
                    title: tr(lang, "Sửa Lỗi Windows (24)", "Windows Repair (24)"),
                    desc: tr(lang, "Reset mạng, Store, USB Token, SFC/DISM & gỡ rác", "Network, Store, USB Token, SFC/DISM fixes"),
                    tint_bg: p.badge_amber_bg,
                    tint_fg: p.badge_amber_fg,
                },
                ToolCardDef {
                    page: NavPage::BackupRestore,
                    group: 3,
                    code: "BKP",
                    title: tr(lang, "Sao Lưu & Phục Hồi", "Backup & Restore"),
                    desc: tr(lang, "Robocopy 8 luồng 8 thư mục + Restore Point", "8-thread Robocopy for 8 folders + Restore Point"),
                    tint_bg: p.badge_amber_bg,
                    tint_fg: p.badge_amber_fg,
                },
                ToolCardDef {
                    page: NavPage::PrinterToolkit,
                    group: 3,
                    code: "PRT",
                    title: tr(lang, "Máy In & Share LAN", "Printer & LAN Share"),
                    desc: tr(lang, "Fix 0x11b/0x709, Canon LBP 2900 & 41 hãng", "Fix 0x11b/0x709, Canon CAPT & 41 vendors"),
                    tint_bg: p.badge_amber_bg,
                    tint_fg: p.badge_amber_fg,
                },
                ToolCardDef {
                    page: NavPage::LicenseClean,
                    group: 3,
                    code: "KEY",
                    title: tr(lang, "Gỡ Crack & Bản Quyền", "License & KMS Clean"),
                    desc: tr(lang, "Đọc Key OEM BIOS & gỡ sạch KMS/Ohook", "Read BIOS OEM key & clean KMS/Ohook traces"),
                    tint_bg: p.badge_amber_bg,
                    tint_fg: p.badge_amber_fg,
                },
            ];

            let visible: Vec<&ToolCardDef> = all_tools
                .iter()
                .filter(|t| app.home_tab == 0 || t.group == app.home_tab)
                .collect();

            for chunk in visible.chunks(3) {
                components::equal_grid_row(ui, 3, 12.0, |i, ui| {
                    if let Some(tool) = chunk.get(i) {
                        if minimalist_tool_card(ui, p, tool).clicked() {
                            nav_target = Some(tool.page);
                        }
                    }
                });
                ui.add_space(10.0);
            }

            // 5. Sleek Local Drives Strip
            if !app.hardware.drives.is_empty() {
                ui.add_space(6.0);
                components::card(ui, p, |ui| {
                    ui.label(
                        RichText::new(tr(lang, "Dung Lượng Ổ Đĩa", "Local Storage"))
                            .color(p.text_primary)
                            .strong()
                            .size(13.5),
                    );
                    ui.add_space(10.0);
                    let drive_count = app.hardware.drives.len().min(4);
                    components::equal_grid_row(ui, drive_count, 14.0, |idx, ui| {
                        let d = &app.hardware.drives[idx];
                        let used = (d.total_size_gb - d.free_space_gb).max(0.0);
                        let frac = if d.total_size_gb > 0.0 {
                            (used / d.total_size_gb).clamp(0.0, 1.0) as f32
                        } else {
                            0.0
                        };
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        d.drive_letter,
                                        if d.volume_label.trim().is_empty() {
                                            "Local Disk"
                                        } else {
                                            d.volume_label.trim()
                                        }
                                    ))
                                    .color(p.text_primary)
                                    .strong()
                                    .size(12.4),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{:.0}%", frac * 100.0))
                                            .color(p.text_muted)
                                            .size(11.4),
                                    );
                                });
                            });
                            ui.add_space(4.0);
                            // Thanh tiến trình mảnh 5px tối giản
                            let (bar_rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 5.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(bar_rect, CornerRadius::same(3), p.section_divider);
                            let fill_w = (bar_rect.width() * frac).max(4.0);
                            let fill_rect = egui::Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, 5.0));
                            let bar_col = if frac > 0.88 {
                                p.danger_bg
                            } else if frac > 0.72 {
                                p.warning_bg
                            } else {
                                p.accent_cyan
                            };
                            ui.painter().rect_filled(fill_rect, CornerRadius::same(3), bar_col);
                            ui.add_space(4.0);
                            let sub = if is_en {
                                format!("{:.1} GB free / {:.1} GB · {}", d.free_space_gb, d.total_size_gb, d.file_system)
                            } else {
                                format!("Trống {:.1} GB / {:.1} GB · {}", d.free_space_gb, d.total_size_gb, d.file_system)
                            };
                            ui.label(RichText::new(sub).color(p.text_muted).size(11.2));
                        });
                    });
                });
            }

            if let Some(page) = nav_target {
                app.navigate(page);
            }
        });
}

fn minimalist_tool_card(ui: &mut Ui, p: &ThemePalette, tool: &ToolCardDef<'_>) -> egui::Response {
    let resp = Frame::NONE
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0_f32, p.card_border))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_size(Vec2::new(ui.available_width(), 78.0));
            ui.set_max_width(ui.available_width());
            ui.horizontal(|ui| {
                // Huy hiệu chữ hình học tối giản (không dùng emoji màu)
                let (badge_rect, _) = ui.allocate_exact_size(Vec2::new(36.0, 24.0), egui::Sense::hover());
                ui.painter().rect_filled(badge_rect, CornerRadius::same(6), tool.tint_bg);
                ui.painter().text(
                    badge_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    tool.code,
                    egui::FontId::monospace(10.5),
                    tool.tint_fg,
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(tool.title)
                        .color(p.text_primary)
                        .strong()
                        .size(13.2),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("→").color(p.text_muted).size(13.0));
                });
            });
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(RichText::new(tool.desc).color(p.text_muted).size(11.6)).wrap(),
            );
        })
        .response;
    resp.interact(egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}
