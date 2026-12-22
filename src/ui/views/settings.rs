//! Màn hình Cài Đặt (Settings): Ngôn ngữ (Tiếng Việt / English), Chế độ Sáng/Tối,
//! Chế độ Dry-Run/Cài Thật, Thư mục tải mặc định & Thông tin hệ thống.

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, NavPage};
use crate::services::win32_native;
use crate::ui::components;
use crate::ui::i18n::{tr, AppLanguage};
use crate::ui::theme::{AppThemeMode, ThemePalette};

pub fn render(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    components::page_header(
        ui,
        p,
        tr(lang, "⚙ Cài Đặt Ứng Dụng (Settings)", "⚙ Application Settings"),
        tr(
            lang,
            "Tùy chỉnh ngôn ngữ hiển thị (Tiếng Việt / English), giao diện Sáng / Tối, chế độ chạy an toàn và thư mục làm việc.",
            "Customize display language (Vietnamese / English), Dark / Light appearance, execution safety mode, and default working folders.",
        ),
    );

    egui::ScrollArea::vertical()
        .id_salt("settings_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Hàng 1: Ngôn ngữ & Giao diện Sáng/Tối (2 thẻ cân bằng nhau)
            components::equal_grid_row(ui, 2, 14.0, |col, ui| {
                if col == 0 {
                    components::uniform_card(ui, p, 140.0, |ui| {
                        components::section_title(
                            ui,
                            p,
                            tr(lang, "🌐 Ngôn Ngữ Hiển Thị (Language)", "🌐 Display Language"),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr(
                                    lang,
                                    "Chuyển đổi tức thì toàn bộ giao diện giữa Tiếng Việt và Tiếng Anh.",
                                    "Switch the entire application interface immediately between Vietnamese and English.",
                                ))
                                .color(p.text_muted)
                                .size(12.0),
                            )
                            .wrap(),
                        );
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            let is_vi = app.lang == AppLanguage::Vi;
                            let vi_clicked = if is_vi {
                                components::primary_btn(ui, p, "🇻🇳 Tiếng Việt (Mặc định)").clicked()
                            } else {
                                components::secondary_btn(ui, p, "🇻🇳 Tiếng Việt").clicked()
                            };
                            if vi_clicked && !is_vi {
                                app.lang = AppLanguage::Vi;
                                app.save_ui_prefs();
                            }

                            let en_clicked = if !is_vi {
                                components::primary_btn(ui, p, "🇺🇸 English (Active)").clicked()
                            } else {
                                components::secondary_btn(ui, p, "🇺🇸 English").clicked()
                            };
                            if en_clicked && is_vi {
                                app.lang = AppLanguage::En;
                                app.save_ui_prefs();
                            }
                        });
                    });
                } else {
                    components::uniform_card(ui, p, 140.0, |ui| {
                        components::section_title(
                            ui,
                            p,
                            tr(lang, "🎨 Giao Diện Sáng / Tối (Theme)", "🎨 Appearance (Light / Dark)"),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr(
                                    lang,
                                    "Đồng bộ màu sắc toàn bộ thanh trên cùng, thanh bên trái và tất cả 15 màn hình chức năng.",
                                    "Synchronizes colors across the top bar, sidebar, dialogs, and all 15 functional screens.",
                                ))
                                .color(p.text_muted)
                                .size(12.0),
                            )
                            .wrap(),
                        );
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            let is_dark = app.theme_mode == AppThemeMode::Dark;
                            let dark_clicked = if is_dark {
                                components::primary_btn(
                                    ui,
                                    p,
                                    tr(lang, "🌙 Chế Độ Tối (Đang dùng)", "🌙 Dark Mode (Active)"),
                                )
                                .clicked()
                            } else {
                                components::secondary_btn(
                                    ui,
                                    p,
                                    tr(lang, "🌙 Chế Độ Tối", "🌙 Dark Mode"),
                                )
                                .clicked()
                            };
                            if dark_clicked && !is_dark {
                                app.theme_mode = AppThemeMode::Dark;
                                app.save_ui_prefs();
                            }

                            let light_clicked = if !is_dark {
                                components::primary_btn(
                                    ui,
                                    p,
                                    tr(lang, "☀ Chế Độ Sáng (Đang dùng)", "☀ Light Mode (Active)"),
                                )
                                .clicked()
                            } else {
                                components::secondary_btn(
                                    ui,
                                    p,
                                    tr(lang, "☀ Chế Độ Sáng", "☀ Light Mode"),
                                )
                                .clicked()
                            };
                            if light_clicked && is_dark {
                                app.theme_mode = AppThemeMode::Light;
                                app.save_ui_prefs();
                            }
                        });
                    });
                }
            });

            ui.add_space(14.0);

            // Hàng 2: Chế độ an toàn & Thư mục làm việc
            components::equal_grid_row(ui, 2, 14.0, |col, ui| {
                if col == 0 {
                    components::uniform_card(ui, p, 160.0, |ui| {
                        components::section_title(
                            ui,
                            p,
                            tr(lang, "🛡 Chế Độ Hoạt Động (Cài Win 1-Click)", "🛡 Execution Mode (1-Click Reinstall)"),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr(
                                    lang,
                                    "DRY-RUN chỉ mô phỏng và xuất script kiểm tra an toàn. Chế độ CÀI THẬT sẽ chỉnh sửa BCD & khởi động WinPE để cài mới Windows.",
                                    "DRY-RUN safely simulates and exports scripts without modifying disks or BCD. REAL MODE prepares WinPE & BCD to reinstall Windows.",
                                ))
                                .color(p.text_muted)
                                .size(12.0),
                            )
                            .wrap(),
                        );
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .radio(
                                    app.is_dry_run,
                                    tr(lang, "🛡 DRY-RUN An Toàn", "🛡 Safe DRY-RUN"),
                                )
                                .clicked()
                                && !app.is_dry_run
                            {
                                app.is_dry_run = true;
                                app.reinstall_plan.is_dry_run = true;
                                app.save_ui_prefs();
                            }
                            if ui
                                .radio(
                                    !app.is_dry_run,
                                    tr(lang, "⚠ Chế Độ Cài Thật (Real Mode)", "⚠ Real Install Mode"),
                                )
                                .clicked()
                                && app.is_dry_run
                            {
                                app.request_enable_real_mode();
                            }
                        });
                        ui.add_space(10.0);
                        if components::secondary_btn(
                            ui,
                            p,
                            tr(lang, "⚙ Mở Trang Tối Ưu & Phần Mềm →", "⚙ Open Optimizer & Software Page →"),
                        )
                        .clicked()
                        {
                            app.navigate(NavPage::OptimizerSoftware);
                        }
                    });
                } else {
                    components::uniform_card(ui, p, 160.0, |ui| {
                        components::section_title(
                            ui,
                            p,
                            tr(lang, "📁 Thư Mục Tải ISO & Dữ Liệu Cấu Hình", "📁 Default Download & Config Folders"),
                        );
                        ui.label(
                            RichText::new(tr(lang, "Thư mục lưu ISO tải về:", "ISO Download Directory:"))
                                .color(p.text_muted)
                                .size(11.8),
                        );
                        if components::path_picker_row(
                            ui,
                            p,
                            &mut app.iso_download_dir,
                            tr(lang, "Chọn thư mục lưu ISO...", "Select ISO download folder..."),
                            tr(lang, "📂 Chọn", "📂 Browse"),
                        ) {
                            if let Some(d) = rfd::FileDialog::new().pick_folder() {
                                app.iso_download_dir = d.to_string_lossy().to_string();
                            }
                        }
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            if components::secondary_btn(
                                ui,
                                p,
                                tr(lang, "📂 Mở Thư Mục Ứng Dụng", "📂 Open App Directory"),
                            )
                            .clicked()
                            {
                                win32_native::open_shell_target(
                                    &app.store.base_dir().to_string_lossy(),
                                );
                            }
                            if components::secondary_btn(
                                ui,
                                p,
                                tr(lang, "🔄 Quét Lại Phần Cứng", "🔄 Rescan Hardware"),
                            )
                            .clicked()
                            {
                                app.trigger_hardware_scan(ctx.clone());
                            }
                        });
                    });
                }
            });

            ui.add_space(14.0);

            // Hàng 3: Thông Tin Hệ Thống & Phần About (Giới Thiệu)
            components::equal_grid_row(ui, 2, 14.0, |col, ui| {
                if col == 0 {
                    components::uniform_card(ui, p, 175.0, |ui| {
                        components::section_title(
                            ui,
                            p,
                            tr(lang, "ℹ Thông Tin Hệ Thống & Quyền Hạn", "ℹ System & Privilege Summary"),
                        );
                        let is_en = lang == AppLanguage::En;
                        ui.horizontal_wrapped(|ui| {
                            components::badge(
                                ui,
                                &app.hardware.header_hardware_badge(),
                                p.badge_blue_bg,
                                p.badge_blue_fg,
                            );
                            components::badge(
                                ui,
                                &app.hardware.tpm_short_badge_i18n(is_en),
                                if app.hardware.has_tpm20 { p.badge_green_bg } else { p.badge_amber_bg },
                                if app.hardware.has_tpm20 { p.badge_green_fg } else { p.badge_amber_fg },
                            );
                            components::badge(
                                ui,
                                &app.hardware.bitlocker_short_badge_i18n(is_en),
                                if app.hardware.bitlocker_encrypted_count == 0 { p.badge_green_bg } else { p.badge_red_bg },
                                if app.hardware.bitlocker_encrypted_count == 0 { p.badge_green_fg } else { p.badge_red_fg },
                            );
                            components::badge(
                                ui,
                                &app.hardware.storage_driver_short_badge_i18n(is_en),
                                if app.hardware.storage_driver_ok { p.badge_green_bg } else { p.badge_red_bg },
                                if app.hardware.storage_driver_ok { p.badge_green_fg } else { p.badge_red_fg },
                            );
                        });
                        ui.add_space(8.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "{}: {}",
                                    tr(lang, "Hệ điều hành", "OS"),
                                    app.hardware.os_full_display()
                                ))
                                .color(p.text_secondary)
                                .size(12.0),
                            )
                            .wrap(),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!("CPU: {}", app.hardware.cpu_name))
                                    .color(p.text_muted)
                                    .size(11.8),
                            )
                            .wrap(),
                        );
                    });
                } else {
                    components::uniform_card(ui, p, 175.0, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(tr(lang, "👤 Giới Thiệu (About)", "👤 About"))
                                    .color(p.text_primary)
                                    .strong()
                                    .size(13.8),
                            );
                            components::badge(
                                ui,
                                &format!("{} v{}", app.branding.app_title, env!("CARGO_PKG_VERSION")),
                                p.badge_blue_bg,
                                p.badge_blue_fg,
                            );
                            components::badge(ui, "MIT License", p.badge_green_bg, p.badge_green_fg);
                        });
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!(
                                "{}: {}  (© 2026)",
                                tr(lang, "Tác giả / Bản quyền", "Author / License"),
                                app.branding.author
                            ))
                            .color(p.text_primary)
                            .strong()
                            .size(12.2),
                        );
                        ui.label(
                            RichText::new(format!("🌐 GitHub: {}", app.branding.github))
                                .color(p.accent_cyan)
                                .size(11.8),
                        );
                        ui.label(
                            RichText::new(format!(
                                "☎ Hotline: {}  ·  ✉ Email: {}",
                                app.branding.hotline, app.branding.email
                            ))
                            .color(p.text_secondary)
                            .size(11.8),
                        );
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if components::primary_btn(
                                ui,
                                p,
                                tr(lang, "🌐 Mở GitHub", "🌐 Open GitHub"),
                            )
                            .clicked()
                            {
                                win32_native::open_shell_target(&app.branding.github);
                            }
                            if components::secondary_btn(
                                ui,
                                p,
                                tr(lang, "📋 Copy Hotline", "📋 Copy Hotline"),
                            )
                            .clicked()
                            {
                                if let Ok(mut cb) = arboard::Clipboard::new() {
                                    let _ = cb.set_text(app.branding.hotline.clone());
                                }
                            }
                            if components::secondary_btn(
                                ui,
                                p,
                                tr(lang, "✉ Gửi Email", "✉ Send Email"),
                            )
                            .clicked()
                            {
                                win32_native::open_shell_target(&format!(
                                    "mailto:{}",
                                    app.branding.email
                                ));
                            }
                        });
                    });
                }
            });
        });
}
