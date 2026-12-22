//! Màn hình 6: Đóng Gói Custom ISO Builder (Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::custom_iso_builder;
use crate::ui::components;
use crate::ui::i18n::tr;
use crate::ui::theme::ThemePalette;

pub fn render(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    components::page_header(
        ui,
        p,
        tr(
            lang,
            "📦 Custom ISO Builder — Đóng Gói Bộ Cài Windows Cá Nhân Hóa",
            "📦 Custom ISO Builder — Create Personalized Windows ISO",
        ),
        tr(
            lang,
            "Trích xuất đúng phiên bản Windows, nhúng sẵn Driver INF, autounattend.xml (Bypass TPM 2.0), bộ tối ưu & phần mềm rồi đóng gói lại thành ISO Bootable.",
            "Export selected Windows edition, inject INF drivers, autounattend.xml (TPM 2.0 Bypass), optimizer & software scripts, then repack into a bootable ISO.",
        ),
    );

    components::split_two_pane(
        ui,
        app,
        0.54,
        "ciso_left",
        |app, ui| {
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(lang, "1. Chọn ISO Gốc & Đường Dẫn Xuất", "1. Source ISO & Output Path"),
                );
                ui.label(
                    RichText::new(tr(lang, "File Windows .iso gốc:", "Source Windows .iso file:"))
                        .color(p.text_muted)
                        .size(11.5),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.custom_iso_req.source_iso_path,
                    tr(lang, "Chọn file Windows .iso gốc...", "Select source Windows .iso..."),
                    tr(lang, "📂 Chọn ISO", "📂 Browse ISO"),
                ) {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("ISO Image", &["iso"])
                        .pick_file()
                    {
                        let s = path.to_string_lossy().to_string();
                        app.custom_iso_req.source_iso_path = s.clone();
                        if app.custom_iso_req.output_iso_path.is_empty() {
                            app.custom_iso_req.output_iso_path = path
                                .with_file_name("AllTech_Custom_Windows.iso")
                                .to_string_lossy()
                                .to_string();
                        }
                        app.inspect_image_async(s, true, ctx.clone());
                    }
                }

                if !app.custom_iso_editions.is_empty() {
                    ui.add_space(6.0);
                    let cur = app
                        .custom_iso_editions
                        .iter()
                        .find(|e| e.index == app.custom_iso_req.image_index)
                        .map(|e| e.display_title())
                        .unwrap_or_else(|| format!("Index {}", app.custom_iso_req.image_index));
                    ui.label(
                        RichText::new(tr(lang, "Phiên bản trích xuất:", "Edition to Export:"))
                            .color(p.text_muted)
                            .size(11.5),
                    );
                    egui::ComboBox::from_id_salt("ciso_ed_cb")
                        .selected_text(cur)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for ed in &app.custom_iso_editions {
                                if ui
                                    .selectable_label(
                                        ed.index == app.custom_iso_req.image_index,
                                        ed.display_title(),
                                    )
                                    .clicked()
                                {
                                    app.custom_iso_req.image_index = ed.index;
                                    app.custom_iso_req.image_name = ed.name.clone();
                                    app.custom_iso_req.image_architecture = ed.architecture.clone();
                                }
                            }
                        });
                }

                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr(lang, "File .iso đầu ra:", "Output .iso file:"))
                        .color(p.text_muted)
                        .size(11.5),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.custom_iso_req.output_iso_path,
                    tr(lang, "Đường dẫn lưu file .iso mới...", "Destination .iso file path..."),
                    tr(lang, "💾 Lưu tại", "💾 Save As"),
                ) {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("ISO Image", &["iso"])
                        .set_file_name("AllTech_Custom_Windows.iso")
                        .save_file()
                    {
                        app.custom_iso_req.output_iso_path = path.to_string_lossy().to_string();
                    }
                }

                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Thư mục Driver INF cần bơm (tùy chọn):",
                        "Extra INF Drivers Folder (optional):",
                    ))
                    .color(p.text_muted)
                    .size(11.5),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.custom_iso_req.extra_drivers_folder,
                    tr(lang, "Thư mục chứa driver .inf...", "Folder containing .inf drivers..."),
                    tr(lang, "📂 Chọn Driver", "📂 Browse"),
                ) {
                    if let Some(d) = rfd::FileDialog::new().pick_folder() {
                        app.custom_iso_req.extra_drivers_folder = d.to_string_lossy().to_string();
                    }
                }
            });

            ui.add_space(10.0);
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(lang, "2. Thành Phần Nhúng Vào Custom ISO", "2. Embedded Custom ISO Components"),
                );
                egui::Grid::new("ciso_user_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(tr(lang, "Tài khoản Local:", "Local Account:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut app.custom_iso_req.local_user)
                                .desired_width(180.0),
                        );
                        ui.end_row();
                        ui.label(tr(lang, "Tên máy tính:", "Computer Name:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut app.custom_iso_req.computer_name)
                                .desired_width(180.0),
                        );
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.checkbox(
                    &mut app.custom_iso_req.embed_unattend,
                    tr(
                        lang,
                        "Nhúng autounattend.xml (bỏ qua OOBE & tạo tài khoản tự động)",
                        "Embed autounattend.xml (skip OOBE & create local account)",
                    ),
                );
                ui.checkbox(
                    &mut app.custom_iso_req.bypass_win11,
                    tr(
                        lang,
                        "Nhúng Bypass TPM 2.0 / Secure Boot / RAM cho Windows 11",
                        "Embed Windows 11 TPM 2.0 / Secure Boot / RAM Bypass",
                    ),
                );
                ui.checkbox(
                    &mut app.custom_iso_req.embed_optimizer,
                    tr(
                        lang,
                        "Nhúng bộ Windows Optimizer (19 tinh chỉnh đang chọn)",
                        "Embed Windows Optimizer (currently selected tweaks)",
                    ),
                );
                ui.checkbox(
                    &mut app.custom_iso_req.embed_softwares,
                    tr(
                        lang,
                        "Nhúng kịch bản tự động cài phần mềm sau cài Win",
                        "Embed auto software installation script for first logon",
                    ),
                );

                ui.add_space(10.0);
                if components::success_btn(
                    ui,
                    p,
                    tr(lang, "📦 Bắt Đầu Đóng Gói Custom ISO", "📦 Build Custom ISO"),
                )
                .clicked()
                    && !app.custom_iso_busy
                {
                    if !app.ensure_admin(tr(lang, "Đóng gói Custom ISO", "Build Custom ISO")) {
                        return;
                    }
                    app.custom_iso_busy = true;
                    app.custom_iso_logs.clear();
                    let req = app.custom_iso_req.clone();
                    let opt = app.optimizer_options.clone();
                    let sw = app.software_catalog.clone();
                    let base = app.store.base_dir().to_path_buf();
                    let tx = app.tx.clone();
                    let ctx_c = ctx.clone();
                    app.rt.spawn(async move {
                        let tx_l = tx.clone();
                        let ctx_l = ctx_c.clone();
                        let (ok, msg) = custom_iso_builder::build_custom_iso(
                            &req,
                            &opt,
                            &sw,
                            &base,
                            move |l| {
                                let _ = tx_l.send(AppEvent::LogLine {
                                    page: NavPage::CustomIso,
                                    line: l,
                                });
                                ctx_l.request_repaint();
                            },
                        )
                        .await;
                        let _ = tx.send(AppEvent::TaskFinished {
                            page: NavPage::CustomIso,
                            ok,
                            message: msg,
                        });
                        ctx_c.request_repaint();
                    });
                }
            });
        },
        |app, ui| {
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Đóng Gói Custom ISO", "📟 Custom ISO Builder Console"),
                &mut app.custom_iso_logs,
                app.custom_iso_busy,
            );
        },
    );
}
