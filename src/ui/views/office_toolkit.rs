//! Màn hình 5: Cài Đặt & Sửa Lỗi Microsoft Office (Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::{license_cleaner, office_backup};
use crate::ui::components;
use crate::ui::i18n::tr;
use crate::ui::theme::ThemePalette;

const OFFICE_PRODUCTS: &[(&str, &str, &str, &str)] = &[
    ("Microsoft Office LTSC 2024 ProPlus (Khuyên dùng)", "Microsoft Office LTSC 2024 ProPlus (Recommended)", "ProPlus2024Volume", "PerpetualVL2024"),
    ("Microsoft Office LTSC 2021 ProPlus", "Microsoft Office LTSC 2021 ProPlus", "ProPlus2021Volume", "PerpetualVL2021"),
    ("Microsoft Office 2019 ProPlus Volume", "Microsoft Office 2019 ProPlus Volume", "ProPlus2019Volume", "PerpetualVL2019"),
    ("Microsoft 365 Apps for Enterprise", "Microsoft 365 Apps for Enterprise", "O365ProPlusRetail", "Current"),
];
const OFFICE_ARCHS: &[&str] = &["64", "32"];
const OFFICE_LANGS: &[(&str, &str)] = &[("English (US)", "en-us"), ("Tiếng Việt (vi-VN)", "vi-vn")];

pub fn render(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    components::page_header(
        ui,
        p,
        tr(
            lang,
            "📄 Office Toolkit — Cài Đặt ODT Chính Chủ & Sửa Lỗi / Dọn Key Office",
            "📄 Office Toolkit — Official ODT Installer, Repair & License Cleaner",
        ),
        tr(
            lang,
            "Tải trực tiếp từ Microsoft CDN, hỗ trợ thêm Project & Visio, sửa lỗi QuickRepair, khôi phục icon & gỡ sạch Ohook/KMS.",
            "Download directly from Microsoft CDN with optional Project/Visio, run QuickRepair, fix icons & clean KMS/Ohook traces.",
        ),
    );

    components::split_two_pane(
        ui,
        app,
        0.54,
        "office_left",
        |app, ui| {
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(
                        lang,
                        "1. Cài Đặt Microsoft Office Chính Chủ (ODT)",
                        "1. Install Official Microsoft Office (ODT)",
                    ),
                );
                let cb_w = (ui.available_width() - 120.0).max(180.0);
                egui::Grid::new("office_cfg_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(tr(lang, "Phiên bản:", "Edition:"));
                        let cur_p = OFFICE_PRODUCTS[app.office_product_idx];
                        egui::ComboBox::from_id_salt("off_prod")
                            .selected_text(tr(lang, cur_p.0, cur_p.1))
                            .width(cb_w)
                            .show_ui(ui, |ui| {
                                for (i, prod) in OFFICE_PRODUCTS.iter().enumerate() {
                                    ui.selectable_value(&mut app.office_product_idx, i, tr(lang, prod.0, prod.1));
                                }
                            });
                        ui.end_row();

                        ui.label(tr(lang, "Kiến trúc:", "Architecture:"));
                        egui::ComboBox::from_id_salt("off_arch")
                            .selected_text(format!("{}-bit", OFFICE_ARCHS[app.office_arch_idx]))
                            .width(cb_w)
                            .show_ui(ui, |ui| {
                                for (i, a) in OFFICE_ARCHS.iter().enumerate() {
                                    ui.selectable_value(&mut app.office_arch_idx, i, format!("{}-bit", a));
                                }
                            });
                        ui.end_row();

                        ui.label(tr(lang, "Ngôn ngữ:", "Language:"));
                        egui::ComboBox::from_id_salt("off_lang")
                            .selected_text(OFFICE_LANGS[app.office_lang_idx].0)
                            .width(cb_w)
                            .show_ui(ui, |ui| {
                                for (i, l) in OFFICE_LANGS.iter().enumerate() {
                                    ui.selectable_value(&mut app.office_lang_idx, i, l.0);
                                }
                            });
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.checkbox(
                    &mut app.office_only_core,
                    tr(
                        lang,
                        "Chỉ cài Word, Excel, PowerPoint (bỏ Access, Publisher, Teams, OneDrive...)",
                        "Install Word, Excel & PowerPoint only (exclude Access, Publisher, Teams, OneDrive...)",
                    ),
                );
                ui.checkbox(
                    &mut app.office_add_project,
                    tr(lang, "Cài kèm Microsoft Project Pro", "Include Microsoft Project Pro"),
                );
                ui.checkbox(
                    &mut app.office_add_visio,
                    tr(lang, "Cài kèm Microsoft Visio Pro", "Include Microsoft Visio Pro"),
                );
                ui.add_space(10.0);
                if components::success_btn(
                    ui,
                    p,
                    tr(lang, "🚀 Tải & Cài Đặt Office Ngay (MS CDN)", "🚀 Download & Install Office (MS CDN)"),
                )
                .clicked()
                    && !app.office_busy
                {
                    if !app.ensure_admin(tr(lang, "Cài đặt Microsoft Office", "Install Microsoft Office")) {
                        return;
                    }
                    app.office_busy = true;
                    app.office_logs.clear();
                    let (prod_vi, prod_en, pid, chan) = OFFICE_PRODUCTS[app.office_product_idx];
                    app.start_global_download(
                        format!("{} ({})", tr(lang, "Tải & Cài Office", "Download & Install Office"), tr(lang, prod_vi, prod_en)),
                        tr(lang, "Đang tải Office Deployment Tool & gói cài từ Microsoft CDN...", "Downloading ODT & Office packages from Microsoft CDN...").to_string(),
                        None,
                        NavPage::OfficeToolkit,
                    );
                    let arch = OFFICE_ARCHS[app.office_arch_idx].to_string();
                    let off_lang = OFFICE_LANGS[app.office_lang_idx].1.to_string();
                    let excl: Vec<String> = if app.office_only_core {
                        ["Access", "Groove", "InfoPath", "Lync", "OneDrive", "OneNote", "Outlook", "Publisher", "Teams"]
                            .iter()
                            .map(|s| s.to_string())
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let add_p = app.office_add_project;
                    let add_v = app.office_add_visio;
                    let tx = app.tx.clone();
                    let ctx_c = ctx.clone();
                    app.rt.spawn(async move {
                        let tx_l = tx.clone();
                        let ctx_l = ctx_c.clone();
                        let (ok, msg) = office_backup::install_office_odt(
                            pid,
                            chan,
                            &arch,
                            &off_lang,
                            &excl,
                            add_p,
                            add_v,
                            move |l| {
                                let _ = tx_l.send(AppEvent::LogLine { page: NavPage::OfficeToolkit, line: l });
                                ctx_l.request_repaint();
                            },
                        )
                        .await;
                        let _ = tx.send(AppEvent::TaskFinished { page: NavPage::OfficeToolkit, ok, message: msg });
                        ctx_c.request_repaint();
                    });
                }
            });

            ui.add_space(10.0);
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(
                        lang,
                        "2. Bảo Trì, Sửa Lỗi & Dọn Bản Quyền Office",
                        "2. Office Maintenance, Repair & License Cleanup",
                    ),
                );
                ui.horizontal_wrapped(|ui| {
                    if components::primary_btn(
                        ui,
                        p,
                        tr(lang, "🔍 Kiểm Tra Bản Quyền / Crack", "🔍 Inspect License / Crack"),
                    )
                    .clicked()
                        && !app.office_busy
                    {
                        app.office_busy = true;
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn(async move {
                            let rep = license_cleaner::inspect_office_license().await;
                            let _ = tx.send(AppEvent::OfficeLicenseScanned(rep));
                            ctx_c.request_repaint();
                        });
                    }
                    if components::warning_btn(
                        ui,
                        p,
                        tr(lang, "🛠 Sửa Nhanh (QuickRepair)", "🛠 Quick Repair"),
                    )
                    .clicked()
                        && !app.office_busy
                    {
                        run_office_maint(app, "quick_repair", ctx.clone());
                    }
                    if components::secondary_btn(
                        ui,
                        p,
                        tr(lang, "📄 Sửa Icon Word/Excel", "📄 Fix Office Icons"),
                    )
                    .clicked()
                        && !app.office_busy
                    {
                        run_office_maint(app, "fix_icons", ctx.clone());
                    }
                    if components::secondary_btn(
                        ui,
                        p,
                        tr(lang, "🧹 Dọn Key / Ohook / KMS", "🧹 Clean KMS / Ohook"),
                    )
                    .clicked()
                        && !app.office_busy
                    {
                        run_office_maint(app, "clean_license", ctx.clone());
                    }
                    if components::danger_btn(
                        ui,
                        p,
                        tr(lang, "🗑 Gỡ Sạch Office", "🗑 Uninstall All Office"),
                    )
                    .clicked()
                        && !app.office_busy
                    {
                        run_office_maint(app, "uninstall_all", ctx.clone());
                    }
                });

                if let Some(rep) = &app.office_report {
                    ui.add_space(8.0);
                    let col = if rep.has_crack_traces() { p.danger_bg } else { p.badge_green_fg };
                    ui.add(egui::Label::new(RichText::new(&rep.headline).strong().color(col)).wrap());
                    for t in &rep.crack_traces {
                        ui.add(egui::Label::new(RichText::new(format!("⚠ {}", t)).color(p.danger_bg).size(11.5)).wrap());
                    }
                    for d in &rep.detail_lines {
                        ui.add(egui::Label::new(RichText::new(d).color(p.text_muted).size(11.0)).wrap());
                    }
                }
            });
        },
        |app, ui| {
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Office Toolkit", "📟 Office Toolkit Console"),
                &mut app.office_logs,
                app.office_busy,
            );
        },
    );
}

fn run_office_maint(app: &mut AllTechnicianApp, key: &'static str, ctx: Context) {
    let lang = app.lang;
    if !app.ensure_admin(tr(lang, "Bảo trì Microsoft Office", "Microsoft Office Maintenance")) {
        return;
    }
    app.office_busy = true;
    let tx = app.tx.clone();
    app.rt.spawn(async move {
        let tx_l = tx.clone();
        let ctx_l = ctx.clone();
        let (ok, msg) = office_backup::run_office_maintenance(key, move |l| {
            let _ = tx_l.send(AppEvent::LogLine { page: NavPage::OfficeToolkit, line: l });
            ctx_l.request_repaint();
        })
        .await;
        let _ = tx.send(AppEvent::TaskFinished { page: NavPage::OfficeToolkit, ok, message: msg });
        ctx.request_repaint();
    });
}
