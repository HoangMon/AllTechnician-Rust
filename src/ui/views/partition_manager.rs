//! Màn hình 11: Chia Ổ & Quản Lý Phân Vùng Trực Tuyến (Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::partition_manager;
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
            "💽 Chia Ổ & Quản Lý Phân Vùng Trực Tuyến",
            "💽 Online Partition Manager",
        ),
        tr(
            lang,
            "Cắt tách phân vùng mới không mất dữ liệu (khóa an toàn giữ ổ C: >= 35 GB), gộp vùng trống liền kề, xóa phân vùng dữ liệu & tắt Hibernation.",
            "Split partitions safely without data loss (35 GB C: floor guard), extend into unallocated space, delete data volumes & disable Hibernation.",
        ),
    );

    ui.horizontal_wrapped(|ui| {
        if components::primary_btn(
            ui,
            p,
            tr(lang, "🔍 Quét Danh Sách Phân Vùng", "🔍 Scan Partitions"),
        )
        .clicked()
            && !app.part_busy
        {
            app.part_busy = true;
            let tx = app.tx.clone();
            let ctx_c = ctx.clone();
            app.rt.spawn(async move {
                let list = partition_manager::get_volume_partitions().await;
                let _ = tx.send(AppEvent::PartitionsScanned(list));
                ctx_c.request_repaint();
            });
        }
        if components::warning_btn(
            ui,
            p,
            tr(lang, "⚡ Tắt Hibernation (Tăng dung lượng cắt)", "⚡ Disable Hibernation (More Shrink Space)"),
        )
        .clicked()
            && !app.part_busy
        {
            if !app.ensure_admin(tr(lang, "Tắt Hibernation", "Disable Hibernation")) {
                return;
            }
            app.part_busy = true;
            let tx = app.tx.clone();
            let ctx_c = ctx.clone();
            app.rt.spawn(async move {
                let tx_l = tx.clone();
                let ctx_l = ctx_c.clone();
                let (ok, msg) = partition_manager::disable_hibernation(move |l| {
                    let _ = tx_l.send(AppEvent::LogLine { page: NavPage::PartitionManager, line: l });
                    ctx_l.request_repaint();
                })
                .await;
                let _ = tx.send(AppEvent::TaskFinished { page: NavPage::PartitionManager, ok, message: msg });
                ctx_c.request_repaint();
            });
        }
    });
    ui.add_space(10.0);

    components::split_two_pane(
        ui,
        app,
        0.54,
        "part_left",
        |app, ui| {
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    tr(lang, "1. Danh Sách Phân Vùng Hiện Có", "1. Available Volumes & Partitions"),
                );
                if app.partitions.is_empty() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr(
                                lang,
                                "Bấm '🔍 Quét Danh Sách Phân Vùng' để hiển thị chi tiết giới hạn cắt/gộp.",
                                "Click '🔍 Scan Partitions' to inspect shrink and extend limits.",
                            ))
                            .color(p.text_muted),
                        )
                        .wrap(),
                    );
                }
                for part in &app.partitions {
                    let selected = app.part_selected_drive == part.drive_letter;
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_label(
                                selected,
                                RichText::new(format!("{} {}", part.drive_letter, part.label))
                                    .color(p.text_primary)
                                    .strong()
                                    .size(13.2),
                            )
                            .clicked()
                        {
                            app.part_selected_drive = part.drive_letter.clone();
                        }
                        let (bg, fg) = if part.is_system {
                            (p.badge_blue_bg, p.badge_blue_fg)
                        } else {
                            (p.badge_green_bg, p.badge_green_fg)
                        };
                        let role = if is_en {
                            if part.is_system { "System (Windows)" } else { "Data" }
                        } else {
                            part.role_badge()
                        };
                        let size_sum = if is_en {
                            format!(
                                "Free {:.1} GB / {:.1} GB ({})",
                                part.free_gb, part.total_gb, part.file_system
                            )
                        } else {
                            part.size_summary()
                        };
                        components::badge(ui, role, bg, fg);
                        ui.label(RichText::new(size_sum).color(p.text_secondary).size(11.8));
                    });
                    ui.add(egui::ProgressBar::new(part.used_percent() / 100.0).desired_height(8.0));
                    let hint = if is_en {
                        format!(
                            "Max shrink: ~{:.1} GB · Max extend: +{:.1} GB",
                            part.max_shrinkable_gb, part.max_extendable_gb
                        )
                    } else {
                        part.shrink_hint()
                    };
                    ui.add(egui::Label::new(RichText::new(hint).color(p.text_muted).size(11.0)).wrap());
                    ui.separator();
                }
            });

            ui.add_space(10.0);
            components::card(ui, p, |ui| {
                components::section_title(
                    ui,
                    p,
                    &if is_en {
                        format!("2. Actions on Drive {}", app.part_selected_drive)
                    } else {
                        format!("2. Thao Tác Trên Ổ {}", app.part_selected_drive)
                    },
                );
                egui::Grid::new("part_ops_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(tr(lang, "Dung lượng tách (GB):", "Split Size (GB):"));
                        ui.add(egui::DragValue::new(&mut app.part_split_gb).range(5..=2000));
                        ui.end_row();
                        ui.label(tr(lang, "Tên ổ mới:", "New Volume Label:"));
                        ui.add(egui::TextEdit::singleline(&mut app.part_split_label).desired_width(160.0));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.checkbox(
                    &mut app.part_auto_merge,
                    tr(
                        lang,
                        "Tự động gộp vùng trống về phân vùng liền trước khi xóa phân vùng",
                        "Auto-merge unallocated space into previous partition when deleting",
                    ),
                );
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if components::success_btn(ui, p, tr(lang, "✂ Tách Ổ Mới", "✂ Split New Drive")).clicked() && !app.part_busy {
                        if !app.ensure_admin(tr(lang, "Tách phân vùng", "Split Partition")) {
                            return;
                        }
                        let drv = app.part_selected_drive.clone();
                        let gb = app.part_split_gb;
                        let lbl = app.part_split_label.clone();
                        let body = if is_en {
                            format!(
                                "You are about to shrink drive {} and create a new {} GB partition labeled '{}'.\n\nPlease make sure no disk-intensive apps are running before proceeding.",
                                drv, gb, lbl
                            )
                        } else {
                            format!(
                                "Bạn sắp thu nhỏ ổ {} để tách ra 1 phân vùng mới dung lượng {} GB với tên '{}'.\n\nHãy đảm bảo không có ứng dụng nào đang ghi dữ liệu lớn vào ổ này trước khi tiếp tục.",
                                drv, gb, lbl
                            )
                        };
                        app.ask_confirm(
                            tr(lang, "⚠ Xác Nhận Tách Phân Vùng", "⚠ Confirm Split Partition"),
                            body,
                            tr(lang, "✂ Xác Nhận Tách", "✂ Confirm Split"),
                            false,
                            crate::ui::dialogs::ConfirmAction::SplitPartition {
                                drive_letter: drv,
                                split_gb: gb,
                                label: lbl,
                            },
                        );
                    }
                    if components::primary_btn(ui, p, tr(lang, "➕ Gộp Vùng Trống", "➕ Extend Volume")).clicked() && !app.part_busy {
                        if !app.ensure_admin(tr(lang, "Mở rộng phân vùng", "Extend Partition")) {
                            return;
                        }
                        app.part_busy = true;
                        let drv = app.part_selected_drive.clone();
                        let tx = app.tx.clone();
                        let ctx_c = ctx.clone();
                        app.rt.spawn(async move {
                            let tx_l = tx.clone();
                            let ctx_l = ctx_c.clone();
                            let (ok, msg) = partition_manager::extend_partition(&drv, move |l| {
                                let _ = tx_l.send(AppEvent::LogLine { page: NavPage::PartitionManager, line: l });
                                ctx_l.request_repaint();
                            })
                            .await;
                            let _ = tx.send(AppEvent::TaskFinished { page: NavPage::PartitionManager, ok, message: msg });
                            ctx_c.request_repaint();
                        });
                    }
                    if components::danger_btn(ui, p, tr(lang, "🗑 Xóa Phân Vùng Dữ Liệu", "🗑 Delete Data Partition")).clicked() && !app.part_busy {
                        if !app.ensure_admin(tr(lang, "Xóa phân vùng", "Delete Partition")) {
                            return;
                        }
                        let drv = app.part_selected_drive.clone();
                        let merge = app.part_auto_merge;
                        let body = if is_en {
                            format!(
                                "DANGER: You are about to PERMANENTLY DELETE partition {}!\n\nALL data on drive {} will be lost and cannot be undone. Are you sure you want to continue?",
                                drv, drv
                            )
                        } else {
                            format!(
                                "NGUY HIỂM: Bạn sắp XÓA VĨNH VIỄN phân vùng {}!\n\nTOÀN BỘ dữ liệu trên ổ {} sẽ bị mất và không thể hoàn tác. Bạn có chắc chắn muốn tiếp tục không?",
                                drv, drv
                            )
                        };
                        app.ask_confirm(
                            tr(lang, "🚨 Cảnh Báo Xóa Phân Vùng", "🚨 Danger: Delete Partition"),
                            body,
                            tr(lang, "🗑 Xác Nhận Xóa Ổ", "🗑 Confirm Delete"),
                            true,
                            crate::ui::dialogs::ConfirmAction::DeletePartition {
                                drive_letter: drv,
                                auto_merge: merge,
                            },
                        );
                    }
                });
            });
        },
        |app, ui| {
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Quản Lý Phân Vùng", "📟 Partition Manager Console"),
                &mut app.part_logs,
                app.part_busy,
            );
        },
    );
}
