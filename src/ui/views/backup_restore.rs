//! Màn hình 10: Sao Lưu & Phục Hồi Dữ Liệu Khách (8 Thư Mục + Bookmarks) & System Restore Point (Song ngữ VI/EN).

use std::path::PathBuf;

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::office_backup;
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
            "💾 Sao Lưu & Phục Hồi Dữ Liệu Khách (Robocopy 8 Luồng)",
            "💾 User Data Backup & Restore (8-Thread Robocopy)",
        ),
        tr(
            lang,
            "Sao lưu siêu tốc Desktop, Documents, Downloads, Pictures, Videos, Music, Zalo Received Files, Bookmarks Chrome/Edge và tạo System Restore Point.",
            "Fast backup & restore of Desktop, Documents, Downloads, Pictures, Videos, Music, Zalo files, Chrome/Edge Bookmarks & System Restore Points.",
        ),
    );

    components::split_two_pane(
        ui,
        app,
        0.54,
        "backup_left",
        |app, ui| {
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(lang, "1. Chọn Thư Mục Cần Sao Lưu", "1. Select Folders to Back Up"),
                );
                for cand in &mut app.backup_candidates {
                    let lbl = if is_en {
                        match cand.key.as_str() {
                            "Desktop" => "🖥 Desktop",
                            "Documents" => "📄 Documents",
                            "Downloads" => "⬇ Downloads",
                            "Pictures" => "🖼 Pictures",
                            "Videos" => "🎬 Videos",
                            "Music" => "🎵 Music",
                            "Zalo" => "💬 Zalo Received Files",
                            "Bookmarks" => "🔖 Chrome / Edge Bookmarks",
                            _ => cand.label.as_str(),
                        }
                    } else {
                        cand.label.as_str()
                    };
                    let sz = if is_en && cand.size_text == "Không có dữ liệu" {
                        "No data"
                    } else {
                        cand.size_text.as_str()
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(
                            &mut cand.is_selected,
                            RichText::new(lbl).color(p.text_primary).strong().size(12.2),
                        );
                        components::badge(ui, sz, p.badge_blue_bg, p.badge_blue_fg);
                    });
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new(tr(lang, "Lưu vào thư mục:", "Destination Folder:"))
                        .color(p.text_muted)
                        .size(11.5),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.backup_dest_dir,
                    r"D:\AllTech_Backup",
                    tr(lang, "📂 Chọn", "📂 Browse"),
                ) {
                    if let Some(d) = rfd::FileDialog::new().pick_folder() {
                        app.backup_dest_dir = d.to_string_lossy().to_string();
                    }
                }
                ui.add_space(10.0);
                if components::success_btn(
                    ui,
                    p,
                    tr(lang, "💾 Bắt Đầu Sao Lưu Ngay (Robocopy /MT:8)", "💾 Start Backup Now (Robocopy /MT:8)"),
                )
                .clicked()
                    && !app.backup_busy
                {
                    let selected: Vec<(String, PathBuf)> = app
                        .backup_candidates
                        .iter()
                        .filter(|c| c.is_selected)
                        .map(|c| (c.key.clone(), c.path.clone()))
                        .collect();
                    let dest = PathBuf::from(&app.backup_dest_dir);
                    app.backup_busy = true;
                    app.backup_logs.clear();
                    let tx = app.tx.clone();
                    let ctx_c = ctx.clone();
                    app.rt.spawn(async move {
                        let tx_l = tx.clone();
                        let ctx_l = ctx_c.clone();
                        let (ok, msg) = office_backup::backup_user_folders(&selected, &dest, move |l| {
                            let _ = tx_l.send(AppEvent::LogLine { page: NavPage::BackupRestore, line: l });
                            ctx_l.request_repaint();
                        })
                        .await;
                        let _ = tx.send(AppEvent::TaskFinished { page: NavPage::BackupRestore, ok, message: msg });
                        ctx_c.request_repaint();
                    });
                }
            });

            ui.add_space(10.0);
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(lang, "2. Phục Hồi Dữ Liệu Từ Bản Sao Lưu", "2. Restore Data From Backup"),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.restore_src_dir,
                    tr(lang, "Chọn thư mục AllTech_Backup_...", "Select AllTech_Backup_... folder"),
                    tr(lang, "📂 Chọn", "📂 Browse"),
                ) {
                    if let Some(d) = rfd::FileDialog::new().pick_folder() {
                        app.restore_src_dir = d.to_string_lossy().to_string();
                    }
                }
                ui.add_space(8.0);
                if components::primary_btn(
                    ui,
                    p,
                    tr(lang, "📥 Phục Hồi Dữ Liệu Về Máy Này", "📥 Restore Data to This PC"),
                )
                .clicked()
                    && !app.backup_busy
                    && !app.restore_src_dir.trim().is_empty()
                {
                    let src = PathBuf::from(&app.restore_src_dir);
                    app.backup_busy = true;
                    let tx = app.tx.clone();
                    let ctx_c = ctx.clone();
                    app.rt.spawn(async move {
                        let tx_l = tx.clone();
                        let ctx_l = ctx_c.clone();
                        let (ok, msg) = office_backup::restore_user_folders(&src, move |l| {
                            let _ = tx_l.send(AppEvent::LogLine { page: NavPage::BackupRestore, line: l });
                            ctx_l.request_repaint();
                        })
                        .await;
                        let _ = tx.send(AppEvent::TaskFinished { page: NavPage::BackupRestore, ok, message: msg });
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
                        "3. Tạo Điểm Khôi Phục Hệ Thống (System Restore Point)",
                        "3. Create Windows System Restore Point",
                    ),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.restore_point_name,
                    tr(lang, "Tên điểm khôi phục...", "Restore point description..."),
                    tr(lang, "🛡 Tạo Điểm", "🛡 Create Point"),
                ) && !app.backup_busy
                {
                    if !app.ensure_admin(tr(lang, "Tạo System Restore Point", "Create System Restore Point")) {
                        return;
                    }
                    app.backup_busy = true;
                    let desc = app.restore_point_name.clone();
                    let tx = app.tx.clone();
                    let ctx_c = ctx.clone();
                    app.rt.spawn(async move {
                        let tx_l = tx.clone();
                        let ctx_l = ctx_c.clone();
                        let (ok, msg) = office_backup::create_system_restore_point(&desc, move |l| {
                            let _ = tx_l.send(AppEvent::LogLine { page: NavPage::BackupRestore, line: l });
                            ctx_l.request_repaint();
                        })
                        .await;
                        let _ = tx.send(AppEvent::TaskFinished { page: NavPage::BackupRestore, ok, message: msg });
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
                tr(lang, "📟 Nhật Ký Sao Lưu & Phục Hồi", "📟 Backup & Restore Console"),
                &mut app.backup_logs,
                app.backup_busy,
            );
        },
    );
}
