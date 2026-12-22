//! Màn hình 8: Sức Khỏe Ổ Cứng S.M.A.R.T · Giải Phóng & Test RAM · Dọn Rác Thông Minh · Vào UEFI (Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::{health_service, win32_native};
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
            "🩺 Sức Khỏe Ổ Cứng (S.M.A.R.T) · Giải Phóng & Test RAM · Dọn Rác Thông Minh",
            "🩺 Disk S.M.A.R.T Health · RAM Optimizer & Tester · Smart Cleanup",
        ),
        tr(
            lang,
            "Đo & dọn Standby RAM trực tiếp bằng Win32 API (NtSetSystemInformation), kiểm tra lỗi RAM 4-pattern thuần Rust không GC & dọn rác 7 danh mục.",
            "Purge Standby RAM via native Win32 API (NtSetSystemInformation), run 4-pattern native RAM stress test & clean 7 safe junk categories.",
        ),
    );

    components::split_two_pane(
        ui,
        app,
        0.54,
        "health_left",
        |app, ui| {
            // 1. RAM Optimizer & Test RAM
            components::card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "1. Bộ Nhớ RAM & Giải Phóng Tức Thì (Win32 Native)",
                            "1. RAM Monitor & Instant Standby Purge (Win32 Native)",
                        ))
                        .color(p.text_primary)
                        .strong()
                        .size(13.8),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(tr(lang, "🔄 Cập nhật", "🔄 Refresh")).clicked() {
                            app.health_ram_snap = win32_native::get_ram_snapshot();
                        }
                    });
                });
                ui.add_space(4.0);
                let r = &app.health_ram_snap;
                let ram_txt = if is_en {
                    format!(
                        "In use: {:.2} GB / {:.2} GB ({}%)  ·  Available: {:.2} GB",
                        r.used_gb, r.total_gb, r.used_percent, r.available_gb
                    )
                } else {
                    format!(
                        "Đang dùng: {:.2} GB / {:.2} GB ({}%)  ·  Còn trống: {:.2} GB",
                        r.used_gb, r.total_gb, r.used_percent, r.available_gb
                    )
                };
                ui.add(egui::Label::new(RichText::new(ram_txt).color(p.text_secondary).size(12.2)).wrap());
                ui.add(
                    egui::ProgressBar::new((r.used_percent as f32 / 100.0).clamp(0.0, 1.0))
                        .show_percentage(),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if components::success_btn(
                        ui,
                        p,
                        tr(lang, "⚡ Giải Phóng RAM + Standby List", "⚡ Purge RAM + Standby List"),
                    )
                    .clicked()
                    {
                        let (freed_mb, trimmed, after) = win32_native::optimize_ram_native();
                        app.health_ram_snap = after;
                        let msg = if is_en {
                            format!(
                                "✓ Freed {:.1} MB RAM (trimmed {} working sets + purged Standby List)!",
                                freed_mb, trimmed
                            )
                        } else {
                            format!(
                                "✓ Đã giải phóng {:.1} MB RAM (dọn Working Set {} tiến trình + Purge Standby List)!",
                                freed_mb, trimmed
                            )
                        };
                        app.health_logs.push(msg);
                    }
                    if components::primary_btn(
                        ui,
                        p,
                        tr(lang, "🔍 Xem Thanh RAM Vật Lý", "🔍 Inspect RAM Modules"),
                    )
                    .clicked()
                        && !app.health_busy
                    {
                        app.health_busy = true;
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn(async move {
                            let list = health_service::get_ram_modules().await;
                            let _ = tx.send(AppEvent::RamModulesScanned(list));
                            ctx_c.request_repaint();
                        });
                    }
                    if components::warning_btn(
                        ui,
                        p,
                        tr(lang, "🧪 Test Lỗi RAM (4-Pattern)", "🧪 RAM Bit-Flip Test (4-Pattern)"),
                    )
                    .clicked()
                        && !app.health_busy
                    {
                        app.health_busy = true;
                        let mb = app.health_ram_test_mb;
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn_blocking(move || {
                            let tx_l = tx.clone();
                            let ctx_l = ctx_c.clone();
                            let (ok, msg) = health_service::run_quick_ram_test_sync(mb, move |l| {
                                let _ = tx_l.send(AppEvent::LogLine { page: NavPage::HardwareHealth, line: l });
                                ctx_l.request_repaint();
                            });
                            let _ = tx.send(AppEvent::TaskFinished { page: NavPage::HardwareHealth, ok, message: msg });
                            ctx_c.request_repaint();
                        });
                    }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr(lang, "Dung lượng Test RAM (MB):", "RAM Test Size (MB):"));
                    ui.add(egui::Slider::new(&mut app.health_ram_test_mb, 128..=2048).step_by(128.0));
                });
                for m in &app.health_ram_modules {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("• {}", m.summary_line()))
                                .color(p.text_muted)
                                .size(11.5),
                        )
                        .wrap(),
                    );
                }
            });

            ui.add_space(10.0);
            // 2. S.M.A.R.T Ổ cứng & CHKDSK & UEFI
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(
                        lang,
                        "2. Sức Khỏe Ổ Cứng (S.M.A.R.T) · CHKDSK · BIOS UEFI",
                        "2. Disk S.M.A.R.T Health · CHKDSK · UEFI Firmware",
                    ),
                );
                ui.horizontal_wrapped(|ui| {
                    if components::primary_btn(
                        ui,
                        p,
                        tr(lang, "🩺 Quét S.M.A.R.T Ổ Cứng", "🩺 Scan Disk S.M.A.R.T"),
                    )
                    .clicked()
                        && !app.health_busy
                    {
                        app.health_busy = true;
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn(async move {
                            let list = health_service::get_disk_smart_health().await;
                            let _ = tx.send(AppEvent::DiskSmartScanned(list));
                            ctx_c.request_repaint();
                        });
                    }
                    if components::secondary_btn(
                        ui,
                        p,
                        tr(lang, "🔍 CHKDSK /scan Ổ C:", "🔍 Online CHKDSK /scan C:"),
                    )
                    .clicked()
                        && !app.health_busy
                    {
                        if !app.ensure_admin("CHKDSK") {
                            return;
                        }
                        app.health_busy = true;
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn(async move {
                            let tx_l = tx.clone();
                            let ctx_l = ctx_c.clone();
                            let (ok, msg) = health_service::run_online_chkdsk("C:", move |l| {
                                let _ = tx_l.send(AppEvent::LogLine { page: NavPage::HardwareHealth, line: l });
                                ctx_l.request_repaint();
                            })
                            .await;
                            let _ = tx.send(AppEvent::TaskFinished { page: NavPage::HardwareHealth, ok, message: msg });
                            ctx_c.request_repaint();
                        });
                    }
                    if components::danger_btn(
                        ui,
                        p,
                        tr(lang, "⚙ Vào BIOS UEFI", "⚙ Reboot to UEFI BIOS"),
                    )
                    .clicked()
                        && !app.health_busy
                    {
                        if !app.ensure_admin(tr(lang, "Khởi động vào UEFI", "Reboot to UEFI")) {
                            return;
                        }
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn(async move {
                            let (ok, msg) = health_service::reboot_to_uefi_firmware(|_| {}).await;
                            let _ = tx.send(AppEvent::TaskFinished { page: NavPage::HardwareHealth, ok, message: msg });
                            ctx_c.request_repaint();
                        });
                    }
                });
                ui.add_space(6.0);
                for d in &app.health_disks {
                    ui.horizontal_wrapped(|ui| {
                        let (bg, fg) = if d.predict_failure {
                            (p.badge_red_bg, p.badge_red_fg)
                        } else if d.is_healthy() {
                            (p.badge_green_bg, p.badge_green_fg)
                        } else {
                            (p.badge_amber_bg, p.badge_amber_fg)
                        };
                        let st_badge = if is_en {
                            if d.predict_failure {
                                "❌ FAILURE PREDICTED (S.M.A.R.T)".to_string()
                            } else if d.is_healthy() {
                                "✓ Healthy".to_string()
                            } else {
                                format!("⚠ Warning ({})", d.health_status)
                            }
                        } else {
                            d.status_badge()
                        };
                        components::badge(ui, &st_badge, bg, fg);
                        ui.add(
                            egui::Label::new(
                                RichText::new(d.header_line()).color(p.text_primary).strong().size(12.5),
                            )
                            .wrap(),
                        );
                    });
                    ui.add(
                        egui::Label::new(RichText::new(d.metrics_line()).color(p.text_muted).size(11.5))
                            .wrap(),
                    );
                    ui.separator();
                }
            });

            ui.add_space(10.0);
            // 3. Smart Cleanup 7 danh mục
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(
                        lang,
                        "3. Dọn Rác Thông Minh (7 Danh Mục An Toàn)",
                        "3. Smart Cleanup (7 Safe Categories)",
                    ),
                );
                ui.horizontal_wrapped(|ui| {
                    if components::primary_btn(
                        ui,
                        p,
                        tr(lang, "🔍 Quét Rác Hệ Thống", "🔍 Scan System Junk"),
                    )
                    .clicked()
                        && !app.health_busy
                    {
                        app.health_busy = true;
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn_blocking(move || {
                            let cats = health_service::scan_smart_cleanup_sync();
                            let _ = tx.send(AppEvent::CleanupScanned(cats));
                            ctx_c.request_repaint();
                        });
                    }
                    if components::success_btn(
                        ui,
                        p,
                        tr(lang, "🧹 Dọn Rác Đã Chọn", "🧹 Clean Selected"),
                    )
                    .clicked()
                        && !app.health_busy
                        && !app.health_cleanup_cats.is_empty()
                    {
                        app.health_busy = true;
                        let cats = app.health_cleanup_cats.clone();
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn_blocking(move || {
                            let tx_l = tx.clone();
                            let ctx_l = ctx_c.clone();
                            let (bytes, files) = health_service::execute_smart_cleanup_sync(&cats, move |l| {
                                let _ = tx_l.send(AppEvent::LogLine { page: NavPage::HardwareHealth, line: l });
                                ctx_l.request_repaint();
                            });
                            let msg = if is_en {
                                format!("✓ Cleaned {} files ({:.1} MB)!", files, bytes as f64 / 1_048_576.0)
                            } else {
                                format!("✓ Đã dọn sạch {} file ({:.1} MB)!", files, bytes as f64 / 1_048_576.0)
                            };
                            let _ = tx.send(AppEvent::TaskFinished { page: NavPage::HardwareHealth, ok: true, message: msg });
                            ctx_c.request_repaint();
                        });
                    }
                    if components::secondary_btn(
                        ui,
                        p,
                        tr(lang, "⏰ Bật Lịch Dọn Hàng Tuần", "⏰ Enable Weekly Auto-Clean"),
                    )
                    .clicked()
                        && !app.health_busy
                    {
                        if !app.ensure_admin(tr(lang, "Đặt lịch dọn rác", "Schedule Auto-Clean")) {
                            return;
                        }
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn(async move {
                            let (ok, msg) = health_service::set_weekly_auto_cleanup(true, |_| {}).await;
                            let _ = tx.send(AppEvent::TaskFinished { page: NavPage::HardwareHealth, ok, message: msg });
                            ctx_c.request_repaint();
                        });
                    }
                });
                ui.add_space(6.0);
                for cat in &mut app.health_cleanup_cats {
                    let cat_title: String = if is_en {
                        match cat.key.as_str() {
                            "temp" => "🗂 Windows & User Temp Files",
                            "wu_cache" => "🔄 Windows Update Download Cache",
                            "browser_cache" => "🌐 Browser Cache (Chrome / Edge / CocCoc)",
                            "prefetch_wer" => "📋 Prefetch, Crash Dumps & WER Logs",
                            "delivery_opt" => "📦 Delivery Optimization Cache",
                            "dx_cache" => "🎮 DirectX / GPU Shader Cache",
                            "recycle_bin" => "🗑 Windows Recycle Bin",
                            _ => cat.title.as_str(),
                        }
                        .to_string()
                    } else {
                        cat.title.clone()
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut cat.is_selected, RichText::new(cat_title).color(p.text_primary).strong().size(12.2));
                        components::badge(ui, &cat.size_text(), p.badge_blue_bg, p.badge_blue_fg);
                    });
                }
            });
        },
        |app, ui| {
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Sức Khỏe Phần Cứng & Dọn Rác", "📟 Hardware Health & Cleanup Console"),
                &mut app.health_logs,
                app.health_busy,
            );
        },
    );
}
