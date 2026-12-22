//! Màn hình 3: Kho Tải ISO Windows & Dán Link Trực Tiếp (Song ngữ VI/EN · Tải 8 luồng IDM).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use egui::{Context, CornerRadius, Frame, Margin, RichText, Stroke, Ui};

use crate::app::{AllTechnicianApp, AppEvent};
use crate::services::{downloader, win32_native};
use crate::ui::components;
use crate::ui::i18n::{tr, AppLanguage};
use crate::ui::theme::{self, ThemePalette};

const CATEGORIES: &[(&str, &str)] = &[
    ("Tất cả", "All"),
    ("Bản Quốc Dân", "Popular"),
    ("Siêu Nhẹ / Tiny", "Lightweight / Tiny"),
    ("Windows 10", "Windows 10"),
    ("Windows 11", "Windows 11"),
    ("LTSC / IoT", "LTSC / IoT"),
    ("Máy Yếu / Cũ", "Low-End / Legacy"),
    ("Win 8.1", "Win 8.1"),
    ("Win 7", "Win 7"),
    ("Windows Server", "Windows Server"),
];

pub fn render(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    components::page_header(
        ui,
        p,
        tr(
            lang,
            "⬇ Kho Tải ISO Windows Chính Chủ & Siêu Nhẹ (Tải 8 Luồng Tốc Độ Cao)",
            "⬇ Official & Lightweight Windows ISO Catalog (8-Thread High-Speed Download)",
        ),
        tr(
            lang,
            "Hỗ trợ Microsoft Official CDN (Fido), Internet Archive Direct (Tiny10/Tiny11/Win7/Win8.1), Google Drive & dán link trực tiếp.",
            "Supports Microsoft Official CDN (Fido), Internet Archive Direct (Tiny10/11/Win7/8.1), Google Drive & direct URL pasting.",
        ),
    );

    // Filter chips
    ui.horizontal_wrapped(|ui| {
        for &(cat_key, cat_en) in CATEGORIES {
            let active = app.iso_filter_cat == cat_key;
            let (bg, fg, border) = if active {
                (p.primary_bg, p.primary_fg, p.primary_bg)
            } else {
                (p.card_bg, p.text_secondary, p.card_border)
            };
            let lbl = tr(lang, cat_key, cat_en);
            let btn = egui::Button::new(RichText::new(lbl).color(fg).strong().size(11.5))
                .fill(bg)
                .stroke(Stroke::new(1.0_f32, border))
                .corner_radius(CornerRadius::same(7));
            if ui.add(btn).clicked() {
                app.iso_filter_cat = cat_key.to_string();
                app.iso_selected_idx = 0;
                app.iso_mirror_idx = 0;
            }
        }
    });
    ui.add_space(8.0);

    // Thanh dán link trực tiếp + thư mục lưu
    components::card(ui, p, |ui| {
        components::equal_grid_row(ui, 2, 14.0, |col, ui| {
            if col == 0 {
                ui.label(
                    RichText::new(tr(lang, "🔗 Dán Link ISO trực tiếp:", "🔗 Paste Direct ISO URL:"))
                        .color(p.text_muted)
                        .size(11.5),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.iso_custom_url,
                    "https://... (.iso / Google Drive / fido:// / archive-item://)",
                    tr(lang, "⬇ Tải Link", "⬇ Download"),
                ) && !app.iso_dl_busy
                    && !app.iso_custom_url.trim().is_empty()
                {
                    let url = app.iso_custom_url.clone();
                    start_download(app, url.clone(), None, None, url, ctx.clone());
                }
            } else {
                ui.label(
                    RichText::new(tr(lang, "📁 Thư mục lưu ISO tải về:", "📁 ISO Download Folder:"))
                        .color(p.text_muted)
                        .size(11.5),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.iso_download_dir,
                    tr(lang, "Thư mục lưu file ISO...", "Destination folder..."),
                    tr(lang, "📂 Đổi Thư Mục", "📂 Browse"),
                ) {
                    if let Some(d) = rfd::FileDialog::new().pick_folder() {
                        app.iso_download_dir = d.to_string_lossy().to_string();
                    }
                }
            }
        });
        // Nếu đang tải từ link dán trực tiếp (không thuộc danh mục ISO), hiển thị tiến trình ngay tại khung này
        if app.iso_dl_target_id.is_none() {
            if let Some(prog) = &app.iso_dl_progress {
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(&prog.status_text)
                            .color(p.accent_cyan)
                            .size(12.0),
                    );
                    if app.iso_dl_busy
                        && components::danger_btn(ui, p, tr(lang, "⏹ Hủy Tải", "⏹ Cancel"))
                            .clicked()
                    {
                        if let Some(flag) = &app.iso_dl_cancel {
                            flag.store(true, Ordering::Relaxed);
                        }
                    }
                });
                ui.add(
                    egui::ProgressBar::new((prog.percent / 100.0).clamp(0.0, 1.0))
                        .show_percentage(),
                );
            }
        }
    });

    ui.add_space(10.0);

    // Lọc danh sách ISO
    let q = app.iso_search.to_ascii_lowercase();
    let filtered: Vec<usize> = app
        .iso_catalog
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            let cat_ok = app.iso_filter_cat == "Tất cả"
                || item.categories.iter().any(|c| c == &app.iso_filter_cat);
            let q_ok = q.is_empty()
                || item.title.to_ascii_lowercase().contains(&q)
                || item.summary.to_ascii_lowercase().contains(&q)
                || item.summary_en.to_ascii_lowercase().contains(&q);
            cat_ok && q_ok
        })
        .map(|(i, _)| i)
        .collect();

    if app.iso_selected_idx >= filtered.len() {
        app.iso_selected_idx = 0;
    }

    components::split_two_pane(
        ui,
        app,
        0.46,
        "iso_master_scroll",
        |app, ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.iso_search)
                    .hint_text(tr(
                        lang,
                        "🔍 Tìm nhanh bộ cài (VD: LTSC, Tiny11, Win 7...)",
                        "🔍 Quick search (e.g. LTSC, Tiny11, Win 7...)",
                    ))
                    .desired_width(ui.available_width()),
            );
            ui.add_space(8.0);
            for (pos, &real_idx) in filtered.iter().enumerate() {
                let item = &app.iso_catalog[real_idx];
                let selected = pos == app.iso_selected_idx;
                let bg = if selected {
                    if p.is_dark { p.sidebar_active_bg } else { p.badge_blue_bg }
                } else {
                    p.card_bg
                };
                let border = if selected { p.card_active_border } else { p.card_border };
                let origin_tag = if lang == AppLanguage::En {
                    if item.is_primary_local() {
                        "💾 Local / NAS"
                    } else if item.is_primary_official_ms() {
                        "✓ Official MS"
                    } else {
                        "⚠ Community"
                    }
                } else {
                    item.source_origin_tag()
                };
                let resp = Frame::NONE
                    .fill(bg)
                    .stroke(Stroke::new(1.2_f32, border))
                    .corner_radius(CornerRadius::same(9))
                    .inner_margin(Margin::same(11))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            components::badge(
                                ui,
                                origin_tag,
                                p.badge_blue_bg,
                                theme::hex_to_color(&item.badge_color, p.accent_cyan),
                            );
                            ui.label(RichText::new(&item.size).color(p.text_muted).size(11.5));
                            let item_key = if !item.id.is_empty() {
                                item.id.as_str()
                            } else {
                                item.title.as_str()
                            };
                            if app.iso_dl_busy
                                && app.iso_dl_target_id.as_deref() == Some(item_key)
                            {
                                let pct = app
                                    .iso_dl_progress
                                    .as_ref()
                                    .map(|pr| pr.percent)
                                    .unwrap_or(0.0);
                                components::badge(
                                    ui,
                                    &format!("⬇ {:.0}%", pct),
                                    p.badge_green_bg,
                                    p.badge_green_fg,
                                );
                            }
                        });
                        ui.add_space(3.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&item.title)
                                    .color(p.text_primary)
                                    .strong()
                                    .size(13.2),
                            )
                            .wrap(),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(&item.build).color(p.text_muted).size(11.0),
                            )
                            .wrap(),
                        );
                    })
                    .response
                    .interact(egui::Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.clicked() {
                    app.iso_selected_idx = pos;
                    app.iso_mirror_idx = 0;
                    app.iso_probe_result = None;
                }
                ui.add_space(6.0);
            }
        },
        |app, ui| {
            egui::ScrollArea::vertical()
                .id_salt("iso_detail_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if let Some(&real_idx) = filtered.get(app.iso_selected_idx) {
                        let item = app.iso_catalog[real_idx].clone();
                        components::card(ui, p, |ui| {
                            let is_en = lang == AppLanguage::En;
                            components::badge(
                                ui,
                                item.badge_i18n(is_en),
                                p.badge_amber_bg,
                                theme::hex_to_color(&item.badge_color, p.badge_amber_fg),
                            );
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&item.title)
                                        .color(p.text_primary)
                                        .strong()
                                        .size(16.5),
                                )
                                .wrap(),
                            );
                            let specs = if is_en {
                                format!(
                                    "Arch: {} | Size: {} | Language: {}",
                                    item.architecture, item.size, item.language
                                )
                            } else {
                                item.specs_line()
                            };
                            ui.label(RichText::new(specs).color(p.accent_cyan).size(12.0));
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(item.summary_i18n(is_en))
                                        .color(p.text_secondary)
                                        .size(12.5),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);
                            for h in item.highlights_i18n(is_en) {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!("• {}", h))
                                            .color(p.text_muted)
                                            .size(12.0),
                                    )
                                    .wrap(),
                                );
                            }
                            ui.add_space(10.0);

                            if !item.mirrors.is_empty() {
                                if app.iso_mirror_idx >= item.mirrors.len() {
                                    app.iso_mirror_idx = 0;
                                }
                                ui.label(
                                    RichText::new(tr(
                                        lang,
                                        "Chọn máy chủ tải (Mirror):",
                                        "Select Download Mirror:",
                                    ))
                                    .color(p.text_primary)
                                    .strong(),
                                );
                                for (mi, m) in item.mirrors.iter().enumerate() {
                                    ui.radio_value(
                                        &mut app.iso_mirror_idx,
                                        mi,
                                        format!("[{}] {}", m.speed_tag, m.name),
                                    );
                                }
                                let item_key = if !item.id.is_empty() {
                                    item.id.clone()
                                } else {
                                    item.title.clone()
                                };
                                let is_this_iso_dl =
                                    app.iso_dl_target_id.as_deref() == Some(item_key.as_str());
                                let mirror = &item.mirrors[app.iso_mirror_idx];
                                ui.add_space(10.0);
                                ui.horizontal_wrapped(|ui| {
                                    if mirror.speed_tag.eq_ignore_ascii_case("External Browser") {
                                        if components::warning_btn(
                                            ui,
                                            p,
                                            tr(lang, "🌐 Mở Trình Duyệt Để Tải", "🌐 Open in Browser"),
                                        )
                                        .clicked()
                                        {
                                            win32_native::open_shell_target(&mirror.url);
                                        }
                                    } else {
                                        if components::success_btn(
                                            ui,
                                            p,
                                            tr(lang, "⚡ Tải ISO (8 Luồng IDM)", "⚡ Download ISO (8 Threads)"),
                                        )
                                        .clicked()
                                            && !app.iso_dl_busy
                                        {
                                            start_download(
                                                app,
                                                mirror.url.clone(),
                                                Some(item.file_name.clone()),
                                                Some(item_key.clone()),
                                                item.title.clone(),
                                                ctx.clone(),
                                            );
                                        }
                                        if components::secondary_btn(
                                            ui,
                                            p,
                                            tr(lang, "📡 Kiểm Tra Link", "📡 Probe Mirror"),
                                        )
                                        .clicked()
                                        {
                                            let url = mirror.url.clone();
                                            let tools = app.store.tools_dir();
                                            let tx = app.tx.clone();
                                            let ctx_c = ctx.clone();
                                            app.rt.spawn(async move {
                                                let res = downloader::probe_mirror(&url, &tools).await;
                                                let _ = tx.send(AppEvent::MirrorProbed(res));
                                                ctx_c.request_repaint();
                                            });
                                        }
                                    }
                                    if app.iso_dl_busy
                                        && is_this_iso_dl
                                        && components::danger_btn(
                                            ui,
                                            p,
                                            tr(lang, "⏹ Hủy Tải", "⏹ Cancel"),
                                        )
                                        .clicked()
                                    {
                                        if let Some(flag) = &app.iso_dl_cancel {
                                            flag.store(true, Ordering::Relaxed);
                                        }
                                    }
                                });
                            }

                            if let Some(probe) = &app.iso_probe_result {
                                ui.add_space(8.0);
                                let col = if probe.is_reachable { p.badge_green_fg } else { p.danger_bg };
                                ui.add(egui::Label::new(RichText::new(&probe.message).color(col).strong().size(12.0)).wrap());
                            }

                            let item_key = if !item.id.is_empty() {
                                item.id.as_str()
                            } else {
                                item.title.as_str()
                            };
                            let is_this_iso_dl =
                                app.iso_dl_target_id.as_deref() == Some(item_key);

                            if is_this_iso_dl {
                                if let Some(prog) = &app.iso_dl_progress {
                                    ui.add_space(10.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&prog.status_text)
                                                .color(p.accent_cyan)
                                                .size(12.0),
                                        )
                                        .wrap(),
                                    );
                                    ui.add(
                                        egui::ProgressBar::new((prog.percent / 100.0).clamp(0.0, 1.0))
                                            .show_percentage(),
                                    );
                                }
                            } else if app.iso_dl_busy {
                                if let Some(active_title) = &app.iso_dl_target_title {
                                    ui.add_space(8.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!(
                                                "{} {}",
                                                tr(lang, "⏳ Đang tải bản khác:", "⏳ Another download is active:"),
                                                active_title
                                            ))
                                            .color(p.text_muted)
                                            .size(11.5),
                                        )
                                        .wrap(),
                                    );
                                }
                            }
                        });
                    }
                });
        },
    );
}

fn start_download(
    app: &mut AllTechnicianApp,
    url: String,
    file_name: Option<String>,
    target_id: Option<String>,
    target_title: String,
    ctx: Context,
) {
    app.iso_dl_busy = true;
    app.iso_dl_progress = None;
    app.iso_dl_target_id = target_id;
    app.iso_dl_target_title = Some(target_title.clone());
    app.start_global_download(
        target_title,
        tr(app.lang, "Đang kết nối máy chủ tải xuống...", "Connecting to download server...")
            .to_string(),
        Some(0.0),
        crate::app::NavPage::IsoCatalog,
    );
    let cancel = Arc::new(AtomicBool::new(false));
    app.iso_dl_cancel = Some(cancel.clone());
    let dest = PathBuf::from(&app.iso_download_dir);
    let tools = app.store.tools_dir();
    let tx = app.tx.clone();

    app.rt.spawn(async move {
        let tx_p = tx.clone();
        let ctx_p = ctx.clone();
        let res = downloader::download_file(&url, &dest, file_name.as_deref(), &tools, cancel, move |p| {
            let _ = tx_p.send(AppEvent::DownloadProgress(p));
            ctx_p.request_repaint();
        })
        .await;
        let _ = tx.send(AppEvent::DownloadFinished(res.map_err(|e| e.to_string())));
        ctx.request_repaint();
    });
}
