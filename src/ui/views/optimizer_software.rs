//! Màn hình 4: Tối Ưu Windows (19 Mục) & Cài Đặt Phần Mềm Tự Động (Song ngữ VI/EN).

use std::time::Duration;

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::{optimizer, process_runner, software_installer};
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
            "⚙ Windows Optimizer (19 Tinh Chỉnh) & Kho Cài Phần Mềm Tự Động",
            "⚙ Windows Optimizer (19 Tweaks) & Auto Software Installer",
        ),
        tr(
            lang,
            "Các lựa chọn tại đây vừa chạy ngay được trên máy hiện tại, vừa tự động nhúng vào quy trình Cài Win 1-Click & Custom ISO.",
            "Selected tweaks and software can be applied immediately on this PC or embedded automatically into 1-Click Reinstall & Custom ISO.",
        ),
    );

    // 2 Tab lớn
    ui.horizontal_wrapped(|ui| {
        let t1 = !app.opt_tab_software;
        let opt_lbl = format!(
            "{} ({}/19)",
            tr(lang, "⚡ Tối Ưu Windows", "⚡ Windows Optimizer"),
            app.optimizer_options.count_enabled()
        );
        let clicked_t1 = if t1 {
            components::primary_btn(ui, p, &opt_lbl).clicked()
        } else {
            components::secondary_btn(ui, p, &opt_lbl).clicked()
        };
        if clicked_t1 {
            app.opt_tab_software = false;
        }

        let sel_sw = app.software_catalog.iter().filter(|s| s.is_selected).count();
        let sw_lbl = format!(
            "{} ({} {})",
            tr(lang, "📦 Cài Phần Mềm Tự Động", "📦 Auto Software Installer"),
            sel_sw,
            tr(lang, "đã chọn", "selected")
        );
        let clicked_t2 = if !t1 {
            components::primary_btn(ui, p, &sw_lbl).clicked()
        } else {
            components::secondary_btn(ui, p, &sw_lbl).clicked()
        };
        if clicked_t2 {
            app.opt_tab_software = true;
        }
    });
    ui.add_space(10.0);

    if !app.opt_tab_software {
        render_optimizer_tab(app, ui, ctx, p);
    } else {
        render_software_tab(app, ui, ctx, p);
    }
}

fn render_optimizer_tab(app: &mut AllTechnicianApp, ui: &mut Ui, _ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    components::card(ui, p, |ui| {
        components::equal_grid_row(ui, 3, 14.0, |col, ui| match col {
            0 => {
                ui.label(
                    RichText::new(tr(lang, "HỆ THỐNG & MẠNG", "SYSTEM & NETWORK"))
                        .color(p.accent_cyan)
                        .strong()
                        .size(12.0),
                );
                ui.add_space(4.0);
                ui.checkbox(&mut app.optimizer_options.enable_dot_net35, tr(lang, "Bật .NET Framework 3.5", "Enable .NET Framework 3.5"));
                ui.checkbox(&mut app.optimizer_options.enable_legacy_components, tr(lang, "Bật Legacy Components & DirectPlay", "Enable Legacy Components & DirectPlay"));
                ui.checkbox(&mut app.optimizer_options.enable_smb1, tr(lang, "Bật SMB 1.0 (Share máy in/NAS cũ)", "Enable SMB 1.0 (Legacy Printer/NAS)"));
                ui.checkbox(&mut app.optimizer_options.enable_network_sharing, tr(lang, "Bật Network Discovery & LAN Sharing", "Enable Network Discovery & LAN Sharing"));
                ui.checkbox(&mut app.optimizer_options.show_this_pc_desktop, tr(lang, "Hiện icon This PC ngoài Desktop", "Show This PC icon on Desktop"));
                ui.checkbox(&mut app.optimizer_options.show_file_extensions, tr(lang, "Hiện đuôi mở rộng file (.exe, .docx)", "Show File Extensions (.exe, .docx)"));
                ui.checkbox(&mut app.optimizer_options.disable_uac, tr(lang, "Giảm thông báo UAC (giữ Store/UWP)", "Reduce UAC Prompts (keep Store/UWP)"));
            }
            1 => {
                ui.label(
                    RichText::new(tr(lang, "GIAO DIỆN & QUẢNG CÁO", "SHELL UI & ADS"))
                        .color(p.accent_cyan)
                        .strong()
                        .size(12.0),
                );
                ui.add_space(4.0);
                ui.checkbox(&mut app.optimizer_options.disable_cortana, tr(lang, "Tắt Cortana", "Disable Cortana"));
                ui.checkbox(&mut app.optimizer_options.disable_copilot_and_bing, tr(lang, "Tắt Windows Copilot & Bing Search", "Disable Windows Copilot & Bing Search"));
                ui.checkbox(&mut app.optimizer_options.hide_meet_people_teams, tr(lang, "Ẩn Meet Now / People / Teams Chat", "Hide Meet Now / People / Teams Chat"));
                ui.checkbox(&mut app.optimizer_options.disable_start_suggestions, tr(lang, "Tắt quảng cáo & gợi ý Start Menu", "Disable Start Menu Ads & Suggestions"));
                ui.checkbox(&mut app.optimizer_options.skip_edge_first_run, tr(lang, "Bỏ qua màn hình chào mừng Edge", "Skip Microsoft Edge First-Run Wizard"));
                ui.checkbox(&mut app.optimizer_options.disable_news_and_interests, tr(lang, "Tắt News and Interests Taskbar", "Disable Taskbar News & Interests"));
            }
            _ => {
                ui.label(
                    RichText::new(tr(lang, "TỐI ƯU SÂU & DỊCH VỤ", "DEEP TWEAKS & SERVICES"))
                        .color(p.accent_cyan)
                        .strong()
                        .size(12.0),
                );
                ui.add_space(4.0);
                ui.checkbox(&mut app.optimizer_options.disable_widgets, tr(lang, "Tắt Widgets Windows 11", "Disable Windows 11 Widgets"));
                ui.checkbox(&mut app.optimizer_options.disable_notifications, tr(lang, "Tắt Toast Notifications", "Disable Toast Notifications"));
                ui.checkbox(&mut app.optimizer_options.remove_one_drive, tr(lang, "Gỡ sạch OneDrive & chặn chạy ngầm", "Remove OneDrive & Block Auto-Start"));
                ui.checkbox(&mut app.optimizer_options.disable_auto_windows_update, tr(lang, "Tắt tự động tải/ép Windows Update", "Disable Automatic Windows Updates"));
                ui.checkbox(&mut app.optimizer_options.disable_windows_defender, tr(lang, "Tắt Windows Defender Real-Time", "Disable Windows Defender Real-Time"));
                ui.checkbox(&mut app.optimizer_options.disable_windows_spotlight, tr(lang, "Tắt Windows Spotlight màn hình khóa", "Disable Lockscreen Windows Spotlight"));
            }
        });

        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            if components::success_btn(
                ui,
                p,
                tr(lang, "⚡ Áp Dụng Tối Ưu Ngay Lên Máy Này", "⚡ Apply Selected Tweaks Now"),
            )
            .clicked()
                && !app.sw_busy
            {
                if !app.ensure_admin(tr(lang, "Áp dụng Windows Optimizer", "Apply Windows Optimizer")) {
                    return;
                }
                app.ask_confirm(
                    tr(lang, "⚠ Xác Nhận Áp Dụng Windows Optimizer", "⚠ Confirm Apply Windows Optimizer"),
                    tr(
                        lang,
                        "Tác vụ này sẽ chỉnh sửa Registry, dịch vụ nền và cấu hình hệ thống Windows theo các mục bạn đã tích chọn.\n\nBạn có chắc chắn muốn áp dụng ngay lên máy này không?",
                        "This action will modify Windows Registry keys, background services, and system policies according to your selected tweaks.\n\nAre you sure you want to apply them to this PC now?",
                    ),
                    tr(lang, "⚡ Xác Nhận Áp Dụng", "⚡ Confirm Apply"),
                    false,
                    crate::ui::dialogs::ConfirmAction::RunOptimizer,
                );
            }
            if components::secondary_btn(ui, p, tr(lang, "✓ Mặc Định Chuẩn", "✓ Recommended Preset")).clicked() {
                app.optimizer_options.apply_default_preset();
                let _ = app.store.save_optimizer_options(&app.optimizer_options);
            }
            if components::secondary_btn(ui, p, tr(lang, "Chọn Tất Cả", "Select All")).clicked() {
                app.optimizer_options.set_all(true);
            }
            if components::secondary_btn(ui, p, tr(lang, "Bỏ Chọn Hết", "Unselect All")).clicked() {
                app.optimizer_options.set_all(false);
            }
            if components::secondary_btn(ui, p, tr(lang, "👁 Xem Script .ps1", "👁 Preview .ps1")).clicked() {
                app.active_dialog = Some(ActiveDialog::ScriptPreview {
                    title: "AutoWin_Optimizer.ps1".into(),
                    content: optimizer::generate_optimizer_script(&app.optimizer_options),
                });
            }
        });
    });

    ui.add_space(10.0);
    components::console_panel_i18n(
        ui,
        p,
        lang,
        tr(lang, "📟 Nhật Ký Thực Thi Optimizer & Phần Mềm", "📟 Optimizer & Software Console"),
        &mut app.sw_logs,
        app.sw_busy,
    );
}

fn render_software_tab(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tr(lang, "Combo nhanh:", "Quick Presets:")).color(p.text_muted).strong());
        for (combo, lbl_vi, lbl_en) in [
            ("essential", "⭐ Cơ Bản", "⭐ Essential"),
            ("office", "💼 Văn Phòng", "💼 Office"),
            ("dev", "💻 Lập Trình", "💻 Developer"),
            ("media", "🎬 Media / Stream", "🎬 Media / Stream"),
        ] {
            if components::secondary_btn(ui, p, tr(lang, lbl_vi, lbl_en)).clicked() {
                for item in &mut app.software_catalog {
                    item.is_selected = item.combos.iter().any(|c| c == combo);
                }
                let _ = app.store.save_software_catalog(&app.software_catalog);
            }
        }
        if components::secondary_btn(ui, p, tr(lang, "Bỏ chọn hết", "Clear All")).clicked() {
            for item in &mut app.software_catalog {
                item.is_selected = false;
            }
        }
        if components::secondary_btn(ui, p, tr(lang, "🔄 Quét lại máy", "🔄 Rescan Installed")).clicked() {
            software_installer::refresh_installed_state(&mut app.software_catalog);
        }
        ui.add(
            egui::TextEdit::singleline(&mut app.sw_search)
                .hint_text(tr(lang, "🔍 Tìm phần mềm...", "🔍 Search software..."))
                .desired_width(180.0),
        );
    });
    ui.add_space(8.0);

    components::split_two_pane(
        ui,
        app,
        0.58,
        "sw_list_scroll",
        |app, ui| {
            let q = app.sw_search.to_ascii_lowercase();
            let is_en = lang == crate::ui::i18n::AppLanguage::En;
            for item in &mut app.software_catalog {
                if !q.is_empty()
                    && !item.name.to_ascii_lowercase().contains(&q)
                    && !item.category.to_ascii_lowercase().contains(&q)
                    && !item.category_en.to_ascii_lowercase().contains(&q)
                    && !item.description.to_ascii_lowercase().contains(&q)
                    && !item.description_en.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                components::card(ui, p, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(
                            &mut item.is_selected,
                            RichText::new(&item.name).color(p.text_primary).strong().size(13.2),
                        );
                        if item.is_installed {
                            components::badge(
                                ui,
                                tr(lang, "✓ Đã cài", "✓ Installed"),
                                p.badge_green_bg,
                                p.badge_green_fg,
                            );
                        }
                        components::badge(ui, &item.method_badge(), p.badge_blue_bg, p.badge_blue_fg);
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{} — {}",
                                item.category_i18n(is_en),
                                item.description_i18n(is_en)
                            ))
                            .color(p.text_muted)
                            .size(11.5),
                        )
                        .wrap(),
                    );
                });
                ui.add_space(6.0);
            }
        },
        |app, ui| {
            components::card(ui, p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if components::success_btn(
                        ui,
                        p,
                        tr(lang, "🚀 Cài Phần Mềm Đã Chọn", "🚀 Install Selected Apps"),
                    )
                    .clicked()
                        && !app.sw_busy
                    {
                        let _ = app.store.save_software_catalog(&app.software_catalog);
                        let script = software_installer::build_auto_install_script(&app.software_catalog, 60);
                        app.start_global_download(
                            tr(lang, "Tải & Cài Phần Mềm Đã Chọn", "Download & Install Selected Apps").to_string(),
                            tr(lang, "Đang khởi chạy tiến trình tải và cài đặt...", "Starting download & installation...").to_string(),
                            None,
                            NavPage::OptimizerSoftware,
                        );
                        run_ps_in_opt(
                            app,
                            script,
                            tr(lang, "✓ Hoàn tất cài đặt các phần mềm đã chọn!", "✓ Finished installing selected apps!"),
                            ctx.clone(),
                        );
                    }
                    if components::primary_btn(ui, p, tr(lang, "⬇ Tải Offline", "⬇ Download Offline")).clicked() && !app.sw_busy {
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                            let script = software_installer::build_download_only_script(
                                &app.software_catalog,
                                &dir.to_string_lossy(),
                            );
                            app.start_global_download(
                                tr(lang, "Tải Bộ Cài Phần Mềm Offline", "Download Offline Installers").to_string(),
                                tr(lang, "Đang tải các gói cài đặt phần mềm...", "Downloading offline software installers...").to_string(),
                                None,
                                NavPage::OptimizerSoftware,
                            );
                            run_ps_in_opt(
                                app,
                                script,
                                tr(lang, "✓ Đã tải xong bộ cài offline!", "✓ Offline installers downloaded!"),
                                ctx.clone(),
                            );
                        }
                    }
                    if components::secondary_btn(ui, p, tr(lang, "👁 Xem Script", "👁 Preview Script")).clicked() {
                        app.active_dialog = Some(ActiveDialog::ScriptPreview {
                            title: "AutoWin_InstallSoftwares.ps1".into(),
                            content: software_installer::build_auto_install_script(&app.software_catalog, 600),
                        });
                    }
                });
            });
            ui.add_space(10.0);
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Cài Đặt Phần Mềm", "📟 Software Installation Console"),
                &mut app.sw_logs,
                app.sw_busy,
            );
        },
    );
}

fn run_ps_in_opt(app: &mut AllTechnicianApp, script: String, ok_msg: &str, ctx: Context) {
    app.sw_busy = true;
    app.sw_logs.clear();
    let ok_msg = ok_msg.to_string();
    let tx = app.tx.clone();
    app.rt.spawn(async move {
        let tx_l = tx.clone();
        let ctx_l = ctx.clone();
        let res = process_runner::run_powershell(
            &script,
            move |line| {
                let _ = tx_l.send(AppEvent::LogLine {
                    page: NavPage::OptimizerSoftware,
                    line,
                });
                ctx_l.request_repaint();
            },
            Duration::from_secs(1800),
        )
        .await;
        let _ = tx.send(AppEvent::TaskFinished {
            page: NavPage::OptimizerSoftware,
            ok: res.success(),
            message: if res.success() {
                ok_msg
            } else {
                format!("Exit code {}: {}", res.exit_code, res.stderr)
            },
        });
        ctx.request_repaint();
    });
}
