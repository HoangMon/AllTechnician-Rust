//! Màn hình 14: Kiểm Tra Key OEM Mainboard & Gỡ Sạch KMS / Crack / Ohook Windows & Office (Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::license_cleaner;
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
            "🧹 Kiểm Tra Bản Quyền OEM Mainboard & Gỡ Sạch Crack / KMS / Ohook",
            "🧹 OEM License Inspector & Deep KMS / Crack / Ohook Cleaner",
        ),
        tr(
            lang,
            "Đọc Key OEM gốc nhúng trong BIOS (OA3xOriginalProductKey), phát hiện dấu vết KMS38 / HWID / TSforge / Ohook và làm sạch triệt để.",
            "Read embedded BIOS OEM Key (OA3xOriginalProductKey), detect KMS38 / HWID / TSforge / Ohook traces, and clean Windows & Office licenses.",
        ),
    );

    components::split_two_pane(
        ui,
        app,
        0.54,
        "lic_left",
        |app, ui| {
            components::card(ui, p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if components::primary_btn(
                        ui,
                        p,
                        tr(lang, "🔍 Quét Trạng Thái Bản Quyền & Crack", "🔍 Scan License & Crack Traces"),
                    )
                    .clicked()
                        && !app.license_busy
                    {
                        app.license_busy = true;
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn(async move {
                            let info = license_cleaner::get_windows_license_status().await;
                            let _ = tx.send(AppEvent::LicenseScanned(info));
                            ctx_c.request_repaint();
                        });
                    }
                    if components::danger_btn(
                        ui,
                        p,
                        tr(lang, "🧹 Gỡ Sạch KMS / Crack / Ohook", "🧹 Deep Clean KMS / Crack / Ohook"),
                    )
                    .clicked()
                        && !app.license_busy
                    {
                        if !app.ensure_admin(tr(lang, "Gỡ sạch Crack & KMS", "Clean KMS & Cracks")) {
                            return;
                        }
                        app.ask_confirm(
                            tr(lang, "⚠ Xác Nhận Gỡ Sạch KMS / Crack", "⚠ Confirm Deep Clean KMS / Crack"),
                            tr(
                                lang,
                                "Tác vụ này sẽ xóa các dịch vụ/tác vụ KMS, gỡ key crack và dọn dấu vết Ohook trong hệ thống Windows & Office.\n\nBạn có chắc chắn muốn thực hiện không?",
                                "This action will remove KMS services/tasks, clear crack keys, and delete Ohook traces from Windows & Office.\n\nAre you sure you want to proceed?",
                            ),
                            tr(lang, "🧹 Xác Nhận Gỡ Sạch", "🧹 Confirm Deep Clean"),
                            true,
                            crate::ui::dialogs::ConfirmAction::CleanKmsAndCrack,
                        );
                    }
                });

                ui.add_space(12.0);
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Key OEM Nhúng Mainboard (BIOS):",
                        "Embedded Motherboard OEM Key (BIOS):",
                    ))
                    .color(p.text_primary)
                    .strong(),
                );
                ui.add_space(4.0);
                if app.license_info.has_oem_key() {
                    ui.horizontal_wrapped(|ui| {
                        components::badge(ui, &app.license_info.oem_key, p.badge_green_bg, p.badge_green_fg);
                        if components::success_btn(
                            ui,
                            p,
                            tr(lang, "✓ Kích Hoạt Bằng Key OEM Này", "✓ Activate Using This OEM Key"),
                        )
                        .clicked()
                            && !app.license_busy
                        {
                            if !app.ensure_admin(tr(lang, "Kích hoạt Key OEM", "Activate OEM Key")) {
                                return;
                            }
                            app.license_busy = true;
                            let key = app.license_info.oem_key.clone();
                            let tx = app.tx.clone();
                            let ctx_c = ctx.clone();
                            app.rt.spawn(async move {
                                let tx_l = tx.clone();
                                let ctx_l = ctx_c.clone();
                                let (ok, msg) = license_cleaner::activate_oem_key(&key, move |l| {
                                    let _ = tx_l.send(AppEvent::LogLine { page: NavPage::LicenseClean, line: l });
                                    ctx_l.request_repaint();
                                })
                                .await;
                                let _ = tx.send(AppEvent::TaskFinished { page: NavPage::LicenseClean, ok, message: msg });
                                ctx_c.request_repaint();
                            });
                        }
                    });
                } else {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr(
                                lang,
                                "Chưa phát hiện Key OEM trong BIOS (hoặc chưa bấm Quét).",
                                "No BIOS OEM key detected yet (or click Scan to check).",
                            ))
                            .color(p.text_muted),
                        )
                        .wrap(),
                    );
                }

                ui.add_space(10.0);
                if !app.license_info.edition_summary.is_empty() {
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Thông tin kích hoạt Windows:",
                            "Windows Activation Details:",
                        ))
                        .color(p.text_primary)
                        .strong(),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(&app.license_info.edition_summary)
                                .color(p.text_secondary)
                                .size(11.8),
                        )
                        .wrap(),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(&app.license_info.expiry_summary)
                                .color(p.accent_cyan)
                                .size(11.8),
                        )
                        .wrap(),
                    );
                }

                ui.add_space(10.0);
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Dấu vết Crack / KMS / Ohook phát hiện:",
                        "Detected Crack / KMS / Ohook Traces:",
                    ))
                    .color(p.text_primary)
                    .strong(),
                );
                if app.license_info.has_kms_traces() {
                    for t in &app.license_info.detected_kms_traces {
                        ui.add(
                            egui::Label::new(RichText::new(format!("⚠ {}", t)).color(p.danger_bg).size(12.0))
                                .wrap(),
                        );
                    }
                } else {
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "✓ Không phát hiện dấu vết Crack/KMS.",
                            "✓ No Crack/KMS traces detected.",
                        ))
                        .color(p.badge_green_fg)
                        .size(12.0),
                    );
                }
            });
        },
        |app, ui| {
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Gỡ Crack & Bản Quyền", "📟 License & KMS Cleaner Console"),
                &mut app.license_logs,
                app.license_busy,
            );
        },
    );
}
