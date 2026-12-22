//! Màn hình 7: Quản Lý Driver (Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::{driver_manager, win32_native};
use crate::ui::components;
use crate::ui::i18n::{tr, AppLanguage};
use crate::ui::theme::ThemePalette;

pub fn render(app: &mut AllTechnicianApp, ui: &mut Ui, ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    components::page_header(
        ui,
        p,
        tr(
            lang,
            "🔧 Quét & Cài Đặt Driver WHQL Chính Hãng",
            "🔧 Driver Manager — Scan & Install Official WHQL Drivers",
        ),
        tr(
            lang,
            "Phát hiện thiết bị thiếu/lỗi Driver (dấu chấm than vàng), tự cài Driver WHQL từ Windows Update, sao lưu DISM & tra cứu Microsoft Update Catalog.",
            "Detect missing/broken PnP devices, auto-install WHQL drivers via Windows Update, backup/restore INF via DISM/PnPUtil & search Microsoft Update Catalog.",
        ),
    );

    ui.horizontal_wrapped(|ui| {
        if components::primary_btn(
            ui,
            p,
            tr(lang, "🔍 Quét Thiết Bị Phần Cứng", "🔍 Scan Hardware Devices"),
        )
        .clicked()
            && !app.driver_busy
        {
            app.driver_busy = true;
            let tx = app.tx.clone();
            let ctx_c = ctx.clone();
            app.rt.spawn(async move {
                let list = driver_manager::scan_hardware_devices().await;
                let _ = tx.send(AppEvent::DriversScanned(list));
                ctx_c.request_repaint();
            });
        }
        if components::success_btn(
            ui,
            p,
            tr(lang, "⚡ Tự Cài Driver WHQL (Windows Update)", "⚡ Auto-Install WHQL (Windows Update)"),
        )
        .clicked()
            && !app.driver_busy
        {
            if !app.ensure_admin(tr(lang, "Cài đặt Driver WHQL", "Install WHQL Drivers")) {
                return;
            }
            app.driver_busy = true;
            app.driver_logs.clear();
            let tx = app.tx.clone();
            let ctx_c = ctx.clone();
            app.rt.spawn(async move {
                let tx_l = tx.clone();
                let ctx_l = ctx_c.clone();
                let (ok, msg) = driver_manager::install_whql_drivers_via_wu(move |l| {
                    let _ = tx_l.send(AppEvent::LogLine { page: NavPage::DriverManager, line: l });
                    ctx_l.request_repaint();
                })
                .await;
                let _ = tx.send(AppEvent::TaskFinished { page: NavPage::DriverManager, ok, message: msg });
                ctx_c.request_repaint();
            });
        }
        if components::secondary_btn(
            ui,
            p,
            tr(lang, "💾 Sao Lưu Driver (DISM)", "💾 Backup Drivers (DISM)"),
        )
        .clicked()
            && !app.driver_busy
        {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                if !app.ensure_admin(tr(lang, "Sao lưu Driver", "Backup Drivers")) {
                    return;
                }
                app.driver_busy = true;
                let tx = app.tx.clone();
                let ctx_c = ctx.clone();
                app.rt.spawn(async move {
                    let tx_l = tx.clone();
                    let ctx_l = ctx_c.clone();
                    let (ok, msg) = driver_manager::export_third_party_drivers(&dir, move |l| {
                        let _ = tx_l.send(AppEvent::LogLine { page: NavPage::DriverManager, line: l });
                        ctx_l.request_repaint();
                    })
                    .await;
                    let _ = tx.send(AppEvent::TaskFinished { page: NavPage::DriverManager, ok, message: msg });
                    ctx_c.request_repaint();
                });
            }
        }
        if components::secondary_btn(
            ui,
            p,
            tr(lang, "📥 Cài Từ Thư Mục INF", "📥 Install From INF Folder"),
        )
        .clicked()
            && !app.driver_busy
        {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                if !app.ensure_admin(tr(lang, "Cài đặt Driver INF", "Install INF Drivers")) {
                    return;
                }
                app.driver_busy = true;
                let tx = app.tx.clone();
                let ctx_c = ctx.clone();
                app.rt.spawn(async move {
                    let tx_l = tx.clone();
                    let ctx_l = ctx_c.clone();
                    let (ok, msg) = driver_manager::install_drivers_from_inf_folder(&dir, move |l| {
                        let _ = tx_l.send(AppEvent::LogLine { page: NavPage::DriverManager, line: l });
                        ctx_l.request_repaint();
                    })
                    .await;
                    let _ = tx.send(AppEvent::TaskFinished { page: NavPage::DriverManager, ok, message: msg });
                    ctx_c.request_repaint();
                });
            }
        }
        ui.checkbox(
            &mut app.driver_only_missing,
            tr(lang, "Chỉ hiện thiết bị thiếu/lỗi", "Show missing/error devices only"),
        );
    });

    ui.add_space(10.0);

    components::split_two_pane(
        ui,
        app,
        0.54,
        "driver_left",
        |app, ui| {
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    &if lang == AppLanguage::En {
                        format!("Hardware Devices ({} items)", app.driver_devices.len())
                    } else {
                        format!("Danh Sách Thiết Bị ({} mục)", app.driver_devices.len())
                    },
                );
                if app.driver_devices.is_empty() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr(
                                lang,
                                "Bấm '🔍 Quét Thiết Bị Phần Cứng' để kiểm tra danh sách Driver.",
                                "Click '🔍 Scan Hardware Devices' to inspect installed and missing drivers.",
                            ))
                            .color(p.text_muted),
                        )
                        .wrap(),
                    );
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt("drv_list")
                        .max_height(260.0)
                        .show(ui, |ui| {
                            for dev in &app.driver_devices {
                                if app.driver_only_missing && !dev.is_missing_or_error() {
                                    continue;
                                }
                                ui.horizontal_wrapped(|ui| {
                                    let (bg, fg) = if dev.is_missing_or_error() {
                                        (p.badge_red_bg, p.badge_red_fg)
                                    } else {
                                        (p.badge_green_bg, p.badge_green_fg)
                                    };
                                    let badge_txt = if lang == AppLanguage::En {
                                        if dev.is_missing_or_error() {
                                            format!("⚠ Missing / Error (Code {})", dev.problem_code)
                                        } else {
                                            "✓ Driver OK".to_string()
                                        }
                                    } else {
                                        dev.status_badge()
                                    };
                                    components::badge(ui, &badge_txt, bg, fg);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&dev.friendly_name)
                                                .color(p.text_primary)
                                                .strong()
                                                .size(12.5),
                                        )
                                        .wrap(),
                                    );
                                });
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(dev.sub_line()).color(p.text_muted).size(11.0),
                                    )
                                    .wrap(),
                                );
                                ui.separator();
                            }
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
                        "Tra Cứu Microsoft Update Catalog (Hardware ID / Tên Driver)",
                        "Search Microsoft Update Catalog (Hardware ID / Driver Name)",
                    ),
                );
                if components::path_picker_row(
                    ui,
                    p,
                    &mut app.driver_catalog_query,
                    tr(lang, r"VD: PCI\VEN_8086... hoặc Intel Wi-Fi 6", r"e.g. PCI\VEN_8086... or Intel Wi-Fi 6"),
                    tr(lang, "🔍 Tìm", "🔍 Search"),
                ) && !app.driver_busy
                    && !app.driver_catalog_query.trim().is_empty()
                {
                    app.driver_busy = true;
                    let q = app.driver_catalog_query.clone();
                    let tx = app.tx.clone();
                    let ctx_c = ctx.clone();
                    app.rt.spawn(async move {
                        let res = driver_manager::search_ms_update_catalog(&q).await;
                        let _ = tx.send(AppEvent::MsCatalogSearched(res));
                        ctx_c.request_repaint();
                    });
                }
                ui.add_space(6.0);
                for item in &app.driver_catalog_results {
                    let avail_w = ui.available_width();
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(avail_w, 0.0),
                        egui::Layout::right_to_left(egui::Align::Min),
                        |ui| {
                            if ui.small_button("🌐 Catalog").clicked() {
                                win32_native::open_shell_target(&item.search_page_url);
                            }
                            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.set_width(ui.available_width().max(80.0));
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&item.title).color(p.text_primary).strong().size(11.8),
                                    )
                                    .wrap(),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(item.meta_line()).color(p.text_muted).size(10.8),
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
                tr(lang, "📟 Nhật Ký Cài Đặt & Sao Lưu Driver", "📟 Driver Manager Console"),
                &mut app.driver_logs,
                app.driver_busy,
            );
        },
    );
}
