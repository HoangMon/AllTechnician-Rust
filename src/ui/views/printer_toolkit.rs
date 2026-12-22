//! Màn hình 12: Máy In & Sửa Lỗi Share LAN (Song ngữ VI/EN).

use egui::{Align, Context, Layout, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::{printer_toolkit, win32_native};
use crate::ui::components;
use crate::ui::dialogs::ActiveDialog;
use crate::ui::i18n::{tr, AppLanguage};
use crate::ui::theme::ThemePalette;

pub fn render(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    let is_en = lang == AppLanguage::En;
    components::page_header(
        ui,
        p,
        tr(
            lang,
            "🖨 Máy In & Sửa Lỗi Share LAN (Win 10 / Win 11 24H2)",
            "🖨 Printer & LAN Share Toolkit (Win 10 / Win 11 24H2)",
        ),
        tr(
            lang,
            "Fix 1-Click 0x0000011b, 0x00000709, 0x00000040, 0x00000bcb, sửa kẹt lệnh Canon LBP 2900/3000 CAPT, tạo Local Port UNC & kho 41 hãng máy in.",
            "1-Click fix for 0x0000011b, 0x00000709, 0x00000040, 0x00000bcb, Canon LBP 2900/3000 CAPT repair, UNC Local Port & 41 official printer drivers.",
        ),
    );

    // Hàng nút sửa lỗi LAN nhanh
    ui.horizontal_wrapped(|ui| {
        if components::success_btn(
            ui,
            p,
            tr(lang, "⚡ Fix Share LAN (6 Bước)", "⚡ Fix LAN Sharing (6 Steps)"),
        )
        .clicked()
            && !app.printer_busy
        {
            run_printer_fn(app, "lan_fix", ctx.clone());
        }
        if components::warning_btn(
            ui,
            p,
            tr(lang, "🖨 Sửa Canon 2900/3000", "🖨 Fix Canon 2900/3000 CAPT"),
        )
        .clicked()
            && !app.printer_busy
        {
            run_printer_fn(app, "canon", ctx.clone());
        }
        if components::primary_btn(
            ui,
            p,
            tr(lang, "🧹 Xóa Kẹt Spooler", "🧹 Clear Print Spooler"),
        )
        .clicked()
            && !app.printer_busy
        {
            run_printer_fn(app, "spooler", ctx.clone());
        }
        if components::secondary_btn(
            ui,
            p,
            tr(lang, "🔑 Lưu Mật Khẩu LAN", "🔑 Save LAN Creds"),
        )
        .clicked()
        {
            app.active_dialog = Some(ActiveDialog::LanCred {
                server: String::new(),
                user: "PrintShare".to_string(),
                pass: String::new(),
            });
        }
        if components::secondary_btn(
            ui,
            p,
            tr(lang, "🔌 Tạo Local Port UNC", "🔌 Add UNC Local Port"),
        )
        .clicked()
        {
            app.active_dialog = Some(ActiveDialog::LocalPort {
                unc_path: r"\\192.168.1.".to_string(),
            });
        }
        if components::secondary_btn(
            ui,
            p,
            tr(lang, "👤 Tạo User PrintShare", "👤 Create PrintShare User"),
        )
        .clicked()
            && !app.printer_busy
        {
            run_printer_fn(app, "print_user", ctx.clone());
        }
        if components::secondary_btn(
            ui,
            p,
            tr(lang, "📄 Cài Lại Print to PDF", "📄 Reinstall Print to PDF"),
        )
        .clicked()
            && !app.printer_busy
        {
            run_printer_fn(app, "pdf", ctx.clone());
        }
    });
    ui.add_space(10.0);

    components::split_two_pane(
        ui,
        app,
        0.56,
        "printer_left",
        |app, ui| {
            // 1. Máy in đã cài
            components::card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "1. Máy In Đang Cài Trên Máy", "1. Installed Printers"))
                            .color(p.text_primary)
                            .strong()
                            .size(13.8),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button(tr(lang, "🔄 Quét máy in", "🔄 Scan Printers"))
                            .clicked()
                            && !app.printer_busy
                        {
                            app.printer_busy = true;
                            let tx = app.tx.clone();
                            let ctx_c = ctx.clone();
                            app.rt.spawn(async move {
                                let list = printer_toolkit::get_installed_printers().await;
                                let _ = tx.send(AppEvent::PrintersScanned(list));
                                ctx_c.request_repaint();
                            });
                        }
                    });
                });
                ui.add_space(6.0);
                let printers = app.installed_printers.clone();
                if printers.is_empty() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr(
                                lang,
                                "Bấm '🔄 Quét máy in' để quản lý máy in đã cài.",
                                "Click '🔄 Scan Printers' to manage installed printers.",
                            ))
                            .color(p.text_muted),
                        )
                        .wrap(),
                    );
                }
                for pr in printers {
                    let badge_txt = if is_en {
                        if pr.is_virtual {
                            "Virtual Printer".to_string()
                        } else if pr.is_default {
                            "⭐ Default".to_string()
                        } else if pr.shared {
                            format!("🔗 Shared: {}", pr.share_name)
                        } else {
                            "Physical Printer".to_string()
                        }
                    } else {
                        pr.default_badge()
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&pr.name).color(p.text_primary).strong().size(12.5));
                        components::badge(ui, &badge_txt, p.badge_blue_bg, p.badge_blue_fg);
                    });
                    let detail = if is_en {
                        format!("Driver: {} · Port: {}", pr.driver_name, pr.port_name)
                    } else {
                        pr.detail_line()
                    };
                    ui.add(egui::Label::new(RichText::new(detail).color(p.text_muted).size(11.0)).wrap());
                    ui.horizontal_wrapped(|ui| {
                        if ui.small_button(tr(lang, "🖨 In Thử", "🖨 Test Page")).clicked() {
                            run_printer_action(app, "testpage", pr.name.clone(), ctx.clone());
                        }
                        if ui.small_button(tr(lang, "⭐ Mặc Định", "⭐ Set Default")).clicked() {
                            run_printer_action(app, "setdefault", pr.name.clone(), ctx.clone());
                        }
                        if ui.small_button("🔗 Share LAN").clicked() {
                            run_printer_action(app, "share", pr.name.clone(), ctx.clone());
                        }
                        if ui.small_button(tr(lang, "🗑 Gỡ", "🗑 Remove")).clicked() {
                            run_printer_action(app, "remove", pr.name.clone(), ctx.clone());
                        }
                    });
                    ui.separator();
                }
            });

            ui.add_space(10.0);
            // 2. Kho 41 Driver Máy In Chính Hãng
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(
                        lang,
                        "2. Kho 41 Dòng Driver Máy In Chính Hãng (VN)",
                        "2. Official Printer Driver Catalog (41 Popular Models)",
                    ),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.printer_search)
                        .hint_text(tr(
                            lang,
                            "🔍 Tìm Canon 2900, HP, Brother, Xprinter, Ricoh...",
                            "🔍 Search Canon 2900, HP, Brother, Xprinter, Ricoh...",
                        ))
                        .desired_width(ui.available_width()),
                );
                ui.add_space(8.0);
                let q = app.printer_search.to_ascii_lowercase();
                for entry in &app.printer_db {
                    if !q.is_empty()
                        && !entry.display_title().to_ascii_lowercase().contains(&q)
                        && !entry.notes.to_ascii_lowercase().contains(&q)
                        && !entry.type_tag.to_ascii_lowercase().contains(&q)
                    {
                        continue;
                    }
                    let avail_w = ui.available_width();
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(avail_w, 0.0),
                        Layout::right_to_left(Align::Min),
                        |ui| {
                            if components::secondary_btn(
                                ui,
                                p,
                                tr(lang, "🌐 Tải Hãng", "🌐 Official Page"),
                            )
                            .clicked()
                            {
                                win32_native::open_shell_target(&entry.official_page_url);
                            }
                            ui.add_space(4.0);
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                ui.set_width(ui.available_width().max(80.0));
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(entry.display_title())
                                            .color(p.text_primary)
                                            .strong()
                                            .size(12.5),
                                    );
                                    components::badge(ui, &entry.type_tag, p.badge_amber_bg, p.badge_amber_fg);
                                });
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&entry.notes).color(p.text_muted).size(11.0),
                                    )
                                    .wrap(),
                                );
                            });
                        },
                    );
                    ui.separator();
                }
            });
        },
        |app, ui| {
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Máy In & Share LAN", "📟 Printer & LAN Share Console"),
                &mut app.printer_logs,
                app.printer_busy,
            );
        },
    );
}

fn run_printer_fn(app: &mut AllTechnicianApp, kind: &'static str, ctx: Context) {
    let lang = app.lang;
    if !app.ensure_admin(tr(lang, "Sửa lỗi Máy In & Share LAN", "Printer & LAN Repair")) {
        return;
    }
    app.printer_busy = true;
    let tx = app.tx.clone();
    app.rt.spawn(async move {
        let tx_l = tx.clone();
        let ctx_l = ctx.clone();
        let log = move |l: String| {
            let _ = tx_l.send(AppEvent::LogLine { page: NavPage::PrinterToolkit, line: l });
            ctx_l.request_repaint();
        };
        let (ok, msg) = match kind {
            "lan_fix" => printer_toolkit::fix_all_lan_printer_errors(log).await,
            "canon" => printer_toolkit::fix_canon_capt_printer(log).await,
            "spooler" => printer_toolkit::clear_print_spooler_queue(log).await,
            "print_user" => printer_toolkit::create_print_share_user("PrintShare", "123456", log).await,
            "pdf" => printer_toolkit::reinstall_print_to_pdf(log).await,
            _ => (false, "Unknown action.".into()),
        };
        let _ = tx.send(AppEvent::TaskFinished { page: NavPage::PrinterToolkit, ok, message: msg });
        ctx.request_repaint();
    });
}

fn run_printer_action(app: &mut AllTechnicianApp, action: &'static str, name: String, ctx: Context) {
    app.printer_busy = true;
    let tx = app.tx.clone();
    app.rt.spawn(async move {
        let tx_l = tx.clone();
        let ctx_l = ctx.clone();
        let (ok, msg) = printer_toolkit::execute_printer_action(action, &name, move |l| {
            let _ = tx_l.send(AppEvent::LogLine { page: NavPage::PrinterToolkit, line: l });
            ctx_l.request_repaint();
        })
        .await;
        let _ = tx.send(AppEvent::TaskFinished { page: NavPage::PrinterToolkit, ok, message: msg });
        ctx.request_repaint();
    });
}
