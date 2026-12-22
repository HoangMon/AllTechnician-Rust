//! Màn hình 15: Quét, Giải Mã / Tắt BitLocker & Xuất Recovery Key (Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::bitlocker;
use crate::ui::components;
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
            "🔓 Quản Lý & Tắt Mã Hóa BitLocker (manage-bde)",
            "🔓 BitLocker Drive Encryption Manager (manage-bde)",
        ),
        tr(
            lang,
            "Kiểm tra nhanh trạng thái BitLocker trên mọi ổ đĩa, tắt giải mã an toàn trước khi cài lại Windows và xuất file Recovery Key dự phòng.",
            "Inspect BitLocker status on all fixed volumes, decrypt drives safely before reinstalling Windows, and export Recovery Keys.",
        ),
    );

    if components::primary_btn(
        ui,
        p,
        tr(lang, "🔍 Quét Trạng Thái BitLocker Toàn Bộ Ổ Đĩa", "🔍 Scan BitLocker Status on All Drives"),
    )
    .clicked()
        && !app.bitlocker_busy
    {
        app.bitlocker_busy = true;
        let tx = app.tx.clone();
        let ctx_c = ctx.clone();
        app.rt.spawn(async move {
            let list = bitlocker::get_bitlocker_volumes().await;
            let _ = tx.send(AppEvent::BitLockerScanned(list));
            ctx_c.request_repaint();
        });
    }
    ui.add_space(10.0);

    components::split_two_pane(
        ui,
        app,
        0.54,
        "bl_left",
        |app, ui| {
            let vols = app.bitlocker_vols.clone();
            if vols.is_empty() {
                components::card(ui, p, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr(
                                lang,
                                "Bấm '🔍 Quét Trạng Thái BitLocker' để kiểm tra các ổ đĩa.",
                                "Click '🔍 Scan BitLocker Status on All Drives' to inspect encryption.",
                            ))
                            .color(p.text_muted),
                        )
                        .wrap(),
                    );
                });
            }
            for v in vols {
                components::card(ui, p, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {} {}",
                                tr(lang, "Ổ", "Drive"),
                                v.drive_letter,
                                v.label
                            ))
                            .color(p.text_primary)
                            .strong()
                            .size(14.0),
                        );
                        let (bg, fg) = if v.is_encrypted_or_protected {
                            (p.badge_red_bg, p.badge_red_fg)
                        } else {
                            (p.badge_green_bg, p.badge_green_fg)
                        };
                        let st_badge = if is_en {
                            if v.is_encrypted_or_protected {
                                "🔒 ENCRYPTED / PROTECTED"
                            } else {
                                "✓ OFF (SAFE)"
                            }
                        } else {
                            v.status_badge()
                        };
                        components::badge(ui, st_badge, bg, fg);
                    });
                    let detail = if is_en {
                        format!(
                            "Status: {} ({}) · Protection: {} · Method: {}",
                            v.conversion_status,
                            v.percentage_encrypted,
                            v.protection_status,
                            v.encryption_method
                        )
                    } else {
                        v.detail_line()
                    };
                    ui.add(egui::Label::new(RichText::new(detail).color(p.text_muted).size(11.5)).wrap());
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if v.is_encrypted_or_protected {
                            if components::danger_btn(
                                ui,
                                p,
                                tr(lang, "🔓 Tắt & Giải Mã BitLocker", "🔓 Decrypt & Disable BitLocker"),
                            )
                            .clicked()
                                && !app.bitlocker_busy
                            {
                                if !app.ensure_admin(tr(lang, "Tắt BitLocker", "Disable BitLocker")) {
                                    return;
                                }
                                let dl = v.drive_letter.clone();
                                let body = if is_en {
                                    format!(
                                        "You are about to disable BitLocker and start decrypting drive {}.\n\nDecryption runs in the background and may take several minutes depending on disk usage. Continue?",
                                        dl
                                    )
                                } else {
                                    format!(
                                        "Bạn sắp tắt BitLocker và bắt đầu giải mã toàn bộ ổ {}.\n\nQuá trình giải mã sẽ chạy nền và có thể mất vài phút tùy dung lượng dữ liệu. Bạn có muốn tiếp tục không?",
                                        dl
                                    )
                                };
                                app.ask_confirm(
                                    tr(lang, "⚠ Xác Nhận Tắt BitLocker", "⚠ Confirm Disable BitLocker"),
                                    body,
                                    tr(lang, "🔓 Xác Nhận Giải Mã", "🔓 Confirm Decrypt"),
                                    true,
                                    crate::ui::dialogs::ConfirmAction::DisableBitLocker {
                                        drive_letter: dl,
                                    },
                                );
                            }
                        } else if components::success_btn(
                            ui,
                            p,
                            tr(lang, "🔒 Bật Mã Hóa BitLocker", "🔒 Enable BitLocker"),
                        )
                        .clicked()
                            && !app.bitlocker_busy
                        {
                            if !app.ensure_admin(tr(lang, "Bật BitLocker", "Enable BitLocker")) {
                                return;
                            }
                            let dl = v.drive_letter.clone();
                            let body = if is_en {
                                format!(
                                    "You are about to ENABLE BitLocker encryption on drive {} (with a new 48-digit Recovery Password).\n\nImportant: Make sure to save the Recovery Key printed in the Console or via 'Export Recovery Key (.txt)' after enabling. Continue?",
                                    dl
                                )
                            } else {
                                format!(
                                    "Bạn sắp BẬT mã hóa BitLocker cho ổ {} (tự động tạo mã Recovery Password 48 số).\n\nQuan trọng: Hãy nhớ lưu lại Recovery Key hiển thị trong Nhật Ký hoặc bấm 'Xuất Recovery Key (.txt)' sau khi bật. Bạn có muốn tiếp tục không?",
                                    dl
                                )
                            };
                            app.ask_confirm(
                                tr(lang, "⚠ Xác Nhận Bật BitLocker", "⚠ Confirm Enable BitLocker"),
                                body,
                                tr(lang, "🔒 Xác Nhận Bật BitLocker", "🔒 Confirm Enable BitLocker"),
                                false,
                                crate::ui::dialogs::ConfirmAction::EnableBitLocker {
                                    drive_letter: dl,
                                },
                            );
                        }
                        if components::secondary_btn(
                            ui,
                            p,
                            tr(lang, "💾 Xuất Recovery Key (.txt)", "💾 Export Recovery Key (.txt)"),
                        )
                        .clicked()
                            && !app.bitlocker_busy
                        {
                            let default_name = format!("BitLocker_Key_{}.txt", v.drive_letter.trim_end_matches(':'));
                            if let Some(save_path) = rfd::FileDialog::new()
                                .set_file_name(&default_name)
                                .add_filter("Text", &["txt"])
                                .save_file()
                            {
                                if !app.ensure_admin(tr(lang, "Xuất Recovery Key", "Export Recovery Key")) {
                                    return;
                                }
                                app.bitlocker_busy = true;
                                let dl = v.drive_letter.clone();
                                let tx = app.tx.clone();
                                let ctx_c = ctx.clone();
                                app.rt.spawn(async move {
                                    let tx_l = tx.clone();
                                    let ctx_l = ctx_c.clone();
                                    let (ok, msg) = bitlocker::export_recovery_key(&dl, &save_path, move |l| {
                                        let _ = tx_l.send(AppEvent::LogLine { page: NavPage::BitLocker, line: l });
                                        ctx_l.request_repaint();
                                    })
                                    .await;
                                    let _ = tx.send(AppEvent::TaskFinished { page: NavPage::BitLocker, ok, message: msg });
                                    ctx_c.request_repaint();
                                });
                            }
                        }
                    });
                });
                ui.add_space(8.0);
            }
        },
        |app, ui| {
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký BitLocker", "📟 BitLocker Console"),
                &mut app.bitlocker_logs,
                app.bitlocker_busy,
            );
        },
    );
}
