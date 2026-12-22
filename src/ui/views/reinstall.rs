//! Màn hình 2: Cài Lại Windows 1-Click chuẩn WinToHDD (Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent};
use crate::services::{reinstall_engine, unattend};
use crate::ui::components;
use crate::ui::dialogs::ActiveDialog;
use crate::ui::i18n::tr;
use crate::ui::theme::ThemePalette;

pub fn render(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    components::page_header(
        ui,
        p,
        tr(
            lang,
            "💿 Cài Lại Windows 1-Click Trực Tiếp Từ Ổ Cứng (WinToHDD / BFOS)",
            "💿 1-Click Windows Reinstall From Local Disk (WinToHDD / BFOS)",
        ),
        tr(
            lang,
            "Chọn file ISO/WIM/ESD → Chọn phiên bản & phân vùng → Bấm thực thi. Hỗ trợ Dry-Run mô phỏng an toàn trước khi cài thật.",
            "Select ISO/WIM/ESD → Choose edition & partitions → Execute. Supports safe Dry-Run simulation before real deployment.",
        ),
    );

    components::split_two_pane(
        ui,
        app,
        0.54,
        "reinstall_left",
        |app, ui| {
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(
                        lang,
                        "1. Chọn Bộ Cài Windows (.ISO / .WIM / .ESD)",
                        "1. Select Windows Image (.ISO / .WIM / .ESD)",
                    ),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.reinstall_plan.source_image_path,
                    tr(lang, r"Đường dẫn file .iso / .wim / .esd...", r"Path to .iso / .wim / .esd..."),
                    tr(lang, "📂 Chọn File", "📂 Browse"),
                ) {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Windows Image", &["iso", "wim", "esd"])
                        .pick_file()
                    {
                        let s = path.to_string_lossy().to_string();
                        app.reinstall_plan.source_image_path = s.clone();
                        app.inspect_image_async(s, false, ctx.clone());
                    }
                }
                ui.add_space(4.0);
                let info_display = if app.reinstall_plan.source_image_path.is_empty() {
                    tr(
                        lang,
                        "Chưa chọn file bộ cài ISO / WIM / ESD.",
                        "No ISO / WIM / ESD image selected yet.",
                    )
                } else {
                    app.reinstall_info_msg.as_str()
                };
                ui.add(
                    egui::Label::new(RichText::new(info_display).color(p.text_muted).size(11.5))
                        .wrap(),
                );

                if !app.reinstall_editions.is_empty() {
                    ui.add_space(6.0);
                    let cur_label = app
                        .reinstall_editions
                        .iter()
                        .find(|e| e.index == app.reinstall_plan.image_index)
                        .map(|e| e.display_title())
                        .unwrap_or_else(|| format!("Index {}", app.reinstall_plan.image_index));
                    egui::ComboBox::from_id_salt("reinstall_edition_cb")
                        .selected_text(cur_label)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for ed in &app.reinstall_editions {
                                if ui
                                    .selectable_label(
                                        ed.index == app.reinstall_plan.image_index,
                                        ed.display_title(),
                                    )
                                    .clicked()
                                {
                                    app.reinstall_plan.image_index = ed.index;
                                    app.reinstall_plan.image_name = ed.name.clone();
                                    app.reinstall_plan.image_architecture = ed.architecture.clone();
                                }
                            }
                        });
                }
            });

            ui.add_space(10.0);
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(lang, "2. Phân Vùng Đích & Ổ Đệm BFOS", "2. Target & BFOS Staging Partitions"),
                );
                let drives = app.hardware.drives.clone();
                let combo_w = (ui.available_width() - 130.0).max(160.0);
                egui::Grid::new("reinstall_drives_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(tr(lang, "Đích cài Windows:", "Target Windows Drive:"));
                        egui::ComboBox::from_id_salt("target_drv")
                            .selected_text(&app.reinstall_plan.target_drive)
                            .width(combo_w)
                            .show_ui(ui, |ui| {
                                for d in &drives {
                                    if ui
                                        .selectable_label(
                                            app.reinstall_plan.target_drive == d.drive_letter,
                                            d.display_name(),
                                        )
                                        .clicked()
                                    {
                                        app.reinstall_plan.target_drive = d.drive_letter.clone();
                                    }
                                }
                            });
                        ui.end_row();

                        ui.label(tr(lang, "Ổ đệm BFOS:", "BFOS Staging Drive:"));
                        egui::ComboBox::from_id_salt("staging_drv")
                            .selected_text(&app.reinstall_plan.staging_drive)
                            .width(combo_w)
                            .show_ui(ui, |ui| {
                                for d in &drives {
                                    if ui
                                        .selectable_label(
                                            app.reinstall_plan.staging_drive == d.drive_letter,
                                            d.display_name(),
                                        )
                                        .clicked()
                                    {
                                        app.reinstall_plan.staging_drive = d.drive_letter.clone();
                                    }
                                }
                            });
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.checkbox(
                    &mut app.reinstall_plan.auto_split_c_for_bfos,
                    tr(
                        lang,
                        "Tự động tách tạm ổ C: làm phân vùng đệm AUTOWIN_BFOS (khi máy chỉ có 1 ổ C:)",
                        "Auto-split C: into temporary AUTOWIN_BFOS staging partition (for single-drive PCs)",
                    ),
                );
                ui.checkbox(
                    &mut app.reinstall_plan.auto_cleanup_bfos_after_install,
                    tr(
                        lang,
                        "Tự động dọn BFOS & gộp trả dung lượng về ổ C: sau khi cài xong",
                        "Auto-clean BFOS & merge space back into C: after installation completes",
                    ),
                );
            });

            ui.add_space(10.0);
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(
                        lang,
                        "3. Tùy Chọn Tự Động Hóa (autounattend.xml & Driver)",
                        "3. Automation Options (autounattend.xml & Drivers)",
                    ),
                );
                egui::Grid::new("reinstall_user_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(tr(lang, "Tài khoản Local:", "Local Account:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut app.reinstall_plan.local_username)
                                .desired_width(180.0),
                        );
                        ui.end_row();
                        ui.label(tr(lang, "Tên máy tính:", "Computer Name:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut app.reinstall_plan.computer_name)
                                .desired_width(180.0),
                        );
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.checkbox(
                    &mut app.reinstall_plan.bypass_win11_requirements,
                    tr(
                        lang,
                        "Bypass TPM 2.0 / Secure Boot / RAM cho Windows 11",
                        "Bypass Windows 11 TPM 2.0 / Secure Boot / RAM checks",
                    ),
                );
                ui.checkbox(
                    &mut app.reinstall_plan.backup_current_drivers,
                    tr(
                        lang,
                        "Tự động sao lưu & bơm lại Driver máy hiện tại (DISM Export)",
                        "Auto-backup & inject current system drivers (DISM Export)",
                    ),
                );
                ui.checkbox(
                    &mut app.reinstall_plan.apply_optimizer_on_first_logon,
                    tr(
                        lang,
                        "Chạy Windows Optimizer (19 tinh chỉnh) ở lần đăng nhập đầu",
                        "Run Windows Optimizer (19 tweaks) on first logon",
                    ),
                );
                ui.checkbox(
                    &mut app.reinstall_plan.install_softwares_on_first_logon,
                    tr(
                        lang,
                        "Tự động cài các phần mềm đã chọn ở lần đăng nhập đầu",
                        "Auto-install selected software on first logon",
                    ),
                );
                ui.checkbox(
                    &mut app.reinstall_plan.auto_reboot_to_winpe,
                    tr(
                        lang,
                        "Tự động khởi động lại vào WinPE sau khi chuẩn bị xong",
                        "Auto-reboot into WinPE immediately after preparation",
                    ),
                );

                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Driver bổ sung (Intel RST/VMD):",
                        "Extra Drivers (Intel RST/VMD):",
                    ))
                    .color(p.text_muted)
                    .size(11.8),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.reinstall_plan.extra_drivers_folder,
                    tr(lang, "Thư mục chứa driver .inf (tùy chọn)...", "Folder containing .inf drivers (optional)..."),
                    tr(lang, "📂 Chọn INF", "📂 Browse INF"),
                ) {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        app.reinstall_plan.extra_drivers_folder =
                            dir.to_string_lossy().to_string();
                    }
                }

                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if components::secondary_btn(
                        ui,
                        p,
                        tr(lang, "🛡 Kiểm Tra TPM Win 11", "🛡 Check Win 11 TPM"),
                    )
                    .clicked()
                    {
                        app.active_dialog = Some(ActiveDialog::Win11Tpm {
                            has_tpm20: app.hardware.has_tpm20,
                            secure_boot: app.hardware.is_secure_boot_enabled,
                            ram_gb: app.hardware.total_ram_gb,
                            selected_bypass: app.reinstall_plan.bypass_win11_requirements,
                        });
                    }
                    if components::secondary_btn(ui, p, "ℹ Intel RST/VMD").clicked() {
                        app.active_dialog = Some(ActiveDialog::IntelRst);
                    }
                    if components::secondary_btn(
                        ui,
                        p,
                        tr(lang, "👁 Xem autounattend.xml", "👁 Preview autounattend.xml"),
                    )
                    .clicked()
                    {
                        let xml = unattend::generate_autounattend_xml(&app.reinstall_plan);
                        app.active_dialog = Some(ActiveDialog::ScriptPreview {
                            title: tr(lang, "Xem trước autounattend.xml", "Preview autounattend.xml").into(),
                            content: xml,
                        });
                    }
                });

                ui.add_space(10.0);
                let btn_label = if app.is_dry_run {
                    tr(lang, "🛡 CHẠY MÔ PHỎNG DRY-RUN AN TOÀN", "🛡 RUN SAFE DRY-RUN SIMULATION")
                } else {
                    tr(
                        lang,
                        "🚀 BẮT ĐẦU CÀI LẠI WINDOWS 1-CLICK (REAL MODE)",
                        "🚀 START 1-CLICK WINDOWS REINSTALL (REAL MODE)",
                    )
                };
                let clicked = if app.is_dry_run {
                    components::success_btn(ui, p, btn_label).clicked()
                } else {
                    components::danger_btn(ui, p, btn_label).clicked()
                };
                if clicked && !app.reinstall_busy {
                    app.reinstall_plan.is_dry_run = app.is_dry_run;
                    if !app.is_dry_run {
                        if !app.ensure_admin(tr(lang, "Cài lại Windows 1-Click", "1-Click Windows Reinstall")) {
                            return;
                        }
                        let body = if lang == crate::ui::i18n::AppLanguage::En {
                            format!(
                                "You are about to run 1-Click Windows Reinstall in REAL MODE!\n\n• Target Drive: {}\n• Edition: {}\n\nThis will modify BCD Bootloader, prepare WinPE staging, and format {} during WinPE setup. Have you backed up all important data?",
                                app.reinstall_plan.target_drive,
                                app.reinstall_plan.image_name,
                                app.reinstall_plan.target_drive
                            )
                        } else {
                            format!(
                                "Bạn sắp chạy Cài Lại Windows 1-Click ở chế độ CÀI THẬT (REAL MODE)!\n\n• Ổ đích: {}\n• Phiên bản: {}\n\nQuá trình này sẽ chỉnh sửa BCD Bootloader, tạo vùng đệm WinPE và định dạng lại ổ {} khi vào WinPE. Bạn đã sao lưu hết dữ liệu quan trọng chưa?",
                                app.reinstall_plan.target_drive,
                                app.reinstall_plan.image_name,
                                app.reinstall_plan.target_drive
                            )
                        };
                        app.ask_confirm(
                            tr(lang, "⚠ Xác Nhận Cài Lại Windows (REAL MODE)", "⚠ Confirm 1-Click Reinstall (REAL MODE)"),
                            body,
                            tr(lang, "🚀 Xác Nhận Cài Thật", "🚀 Confirm Real Install"),
                            true,
                            crate::ui::dialogs::ConfirmAction::RunReinstallRealMode,
                        );
                        return;
                    }
                    app.reinstall_busy = true;
                    app.reinstall_progress = 0.0;
                    app.reinstall_logs.clear();
                    let mut plan = app.reinstall_plan.clone();
                    let opt = app.optimizer_options.clone();
                    let apps_list = app.software_catalog.clone();
                    let base_dir = app.store.base_dir().to_path_buf();
                    let tx = app.tx.clone();
                    let ctx_c = ctx.clone();

                    app.rt.spawn(async move {
                        let tx_p = tx.clone();
                        let ctx_p = ctx_c.clone();
                        let (ok, _dir, summary) = reinstall_engine::execute_reinstall(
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
            });
        },
        |app, ui| {
            components::card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    let st = if app.reinstall_status == "Sẵn sàng" {
                        tr(lang, "Sẵn sàng", "Ready")
                    } else {
                        app.reinstall_status.as_str()
                    };
                    ui.label(RichText::new(st).color(p.text_primary).strong().size(13.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.0}%", app.reinstall_progress))
                                .color(p.accent_cyan)
                                .strong(),
                        );
                    });
                });
                ui.add_space(4.0);
                ui.add(
                    egui::ProgressBar::new((app.reinstall_progress / 100.0).clamp(0.0, 1.0))
                        .animate(app.reinstall_busy),
                );
            });
            ui.add_space(10.0);
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Tiến Trình Cài Windows 1-Click", "📟 1-Click Reinstall Console"),
                &mut app.reinstall_logs,
                app.reinstall_busy,
            );
        },
    );
}
