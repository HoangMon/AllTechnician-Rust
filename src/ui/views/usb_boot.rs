//! Màn hình 13: Tạo USB Boot Windows & USB WinPE Cứu Hộ 2 Phân Vùng Ẩn `0x1C` (Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::{AllTechnicianApp, AppEvent, NavPage};
use crate::services::usb_boot;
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
            "🔌 Tạo USB Boot Windows & USB WinPE Cứu Hộ 2 Phân Vùng Ẩn (0x1C)",
            "🔌 Bootable Windows USB & Dual-Partition Hidden WinPE Creator (0x1C)",
        ),
        tr(
            lang,
            "Tự động cắt install.wim >4GB thành install.swm khi tạo USB chuẩn UEFI/FAT32, hoặc tạo USB WinPE phân vùng Boot ẩn chống virus.",
            "Auto-splits install.wim >4GB into install.swm for UEFI/FAT32, or builds a dual-partition WinPE rescue USB with virus-proof hidden 0x1C boot.",
        ),
    );

    components::split_two_pane(
        ui,
        app,
        0.54,
        "usb_left",
        |app, ui| {
            components::card(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "1. Chọn Ổ USB Flash Drive", "1. Select USB Flash Drive"))
                            .color(p.text_primary)
                            .strong()
                            .size(13.8),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if components::primary_btn(ui, p, tr(lang, "🔄 Quét USB", "🔄 Scan USB")).clicked() && !app.usb_busy {
                            app.usb_busy = true;
                            let tx = app.tx.clone();
                            let ctx_c = ctx.clone();
                            app.rt.spawn(async move {
                                let list = usb_boot::get_usb_disks().await;
                                let _ = tx.send(AppEvent::UsbDisksScanned(list));
                                ctx_c.request_repaint();
                            });
                        }
                    });
                });
                ui.add_space(6.0);
                if app.usb_disks.is_empty() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(tr(
                                lang,
                                "Chưa thấy USB nào (bấm '🔄 Quét USB' sau khi cắm USB >= 4GB).",
                                "No USB drives detected (insert a >=4GB USB drive and click '🔄 Scan USB').",
                            ))
                            .color(p.text_muted),
                        )
                        .wrap(),
                    );
                } else {
                    for (i, u) in app.usb_disks.iter().enumerate() {
                        ui.radio_value(&mut app.usb_selected_idx, i, u.display_title());
                    }
                }
            });

            ui.add_space(10.0);
            components::card(ui, p, |ui| {
                components::section_title(ui, p, tr(lang, "2. Chế Độ Tạo USB Boot", "2. USB Creation Mode"));
                ui.horizontal_wrapped(|ui| {
                    ui.radio_value(
                        &mut app.usb_mode_winpe_dual,
                        false,
                        tr(lang, "💿 USB Cài Windows (1 Phân Vùng)", "💿 Windows Installer USB (1 Partition)"),
                    );
                    ui.radio_value(
                        &mut app.usb_mode_winpe_dual,
                        true,
                        tr(lang, "🚑 USB WinPE Cứu Hộ (2 Phân Vùng Ẩn 0x1C)", "🚑 WinPE Rescue USB (2 Partitions, Hidden 0x1C)"),
                    );
                });
                ui.add_space(8.0);

                if !app.usb_mode_winpe_dual {
                    ui.radio_value(
                        &mut app.usb_use_fat32_gpt,
                        true,
                        tr(lang, "Chuẩn UEFI (GPT + FAT32 · Tự cắt install.wim >4GB)", "UEFI Standard (GPT + FAT32 · Auto-split WIM >4GB)"),
                    );
                    ui.radio_value(
                        &mut app.usb_use_fat32_gpt,
                        false,
                        tr(lang, "Chuẩn Legacy BIOS (MBR + NTFS + bootsect /nt60)", "Legacy BIOS (MBR + NTFS + bootsect /nt60)"),
                    );
                    ui.add_space(6.0);
                    if components::path_picker_row(
                        ui,
                        p,
                        &mut app.usb_win_iso,
                        tr(lang, "Chọn file ISO Windows...", "Select Windows ISO file..."),
                        tr(lang, "📂 Chọn ISO", "📂 Browse ISO"),
                    ) {
                        if let Some(path) = rfd::FileDialog::new().add_filter("ISO", &["iso"]).pick_file() {
                            app.usb_win_iso = path.to_string_lossy().to_string();
                        }
                    }
                    ui.add_space(10.0);
                    if components::danger_btn(
                        ui,
                        p,
                        tr(lang, "🔥 XÓA USB & TẠO USB BOOT WINDOWS", "🔥 FORMAT USB & CREATE WINDOWS BOOT"),
                    )
                    .clicked()
                        && !app.usb_busy
                    {
                        if let Some(dn) = app.usb_disks.get(app.usb_selected_idx).map(|d| d.disk_number) {
                            if !app.ensure_admin(tr(lang, "Tạo USB Boot", "Create Bootable USB")) {
                                return;
                            }
                            let iso = app.usb_win_iso.clone();
                            let fat32 = app.usb_use_fat32_gpt;
                            let body = if lang == crate::ui::i18n::AppLanguage::En {
                                format!(
                                    "WARNING: ALL data on USB Disk {} will be PERMANENTLY ERASED and formatted ({})!\n\nISO: {}\n\nAre you sure you want to format this USB drive?",
                                    dn,
                                    if fat32 { "GPT / FAT32" } else { "MBR / NTFS" },
                                    iso
                                )
                            } else {
                                format!(
                                    "CẢNH BÁO: TOÀN BỘ dữ liệu trên USB Disk {} sẽ bị XÓA SẠCH và định dạng lại ({})!\n\nISO: {}\n\nBạn có chắc chắn muốn format chiếc USB này không?",
                                    dn,
                                    if fat32 { "GPT / FAT32" } else { "MBR / NTFS" },
                                    iso
                                )
                            };
                            app.ask_confirm(
                                tr(lang, "🚨 Xác Nhận Format USB & Tạo USB Boot", "🚨 Confirm Format USB & Create Boot"),
                                body,
                                tr(lang, "🔥 Xác Nhận Xóa & Tạo USB", "🔥 Confirm Format & Create"),
                                true,
                                crate::ui::dialogs::ConfirmAction::CreateWindowsUsb {
                                    disk_number: dn,
                                    iso_path: iso,
                                    use_fat32_gpt: fat32,
                                },
                            );
                        }
                    }
                } else {
                    ui.label(
                        RichText::new(tr(lang, "File ISO WinPE Cứu Hộ:", "WinPE Rescue ISO File:"))
                            .color(p.text_muted)
                            .size(11.5),
                    );
                    if components::path_picker_row(
                        ui,
                        p,
                        &mut app.usb_pe_iso,
                        "Anhdv / NHV / MCBoot ISO...",
                        "📂 WinPE ISO",
                    ) {
                        if let Some(path) = rfd::FileDialog::new().add_filter("ISO", &["iso"]).pick_file() {
                            app.usb_pe_iso = path.to_string_lossy().to_string();
                        }
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "ISO Windows chép kèm vào USB_DATA (tùy chọn):",
                            "Optional Windows ISO to copy to USB_DATA:",
                        ))
                        .color(p.text_muted)
                        .size(11.5),
                    );
                    if components::path_picker_row(
                        ui,
                        p,
                        &mut app.usb_win_iso,
                        tr(lang, "Chọn ISO Windows (không bắt buộc)...", "Select Windows ISO (optional)..."),
                        "📂 Win ISO",
                    ) {
                        if let Some(path) = rfd::FileDialog::new().add_filter("ISO", &["iso"]).pick_file() {
                            app.usb_win_iso = path.to_string_lossy().to_string();
                        }
                    }
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        if components::danger_btn(
                            ui,
                            p,
                            tr(lang, "🚑 Tạo USB WinPE 2 Phân Vùng Ẩn", "🚑 Create Dual-Partition WinPE USB"),
                        )
                        .clicked()
                            && !app.usb_busy
                        {
                            if let Some(dn) = app.usb_disks.get(app.usb_selected_idx).map(|d| d.disk_number) {
                                if !app.ensure_admin(tr(lang, "Tạo USB WinPE", "Create WinPE USB")) {
                                    return;
                                }
                                let pe = app.usb_pe_iso.clone();
                                let win = app.usb_win_iso.clone();
                                let body = if lang == crate::ui::i18n::AppLanguage::En {
                                    format!(
                                        "WARNING: ALL data on USB Disk {} will be PERMANENTLY ERASED to create a 2-partition WinPE Rescue USB!\n\nWinPE ISO: {}\n\nAre you sure you want to proceed?",
                                        dn, pe
                                    )
                                } else {
                                    format!(
                                        "CẢNH BÁO: TOÀN BỘ dữ liệu trên USB Disk {} sẽ bị XÓA SẠCH để tạo USB WinPE Cứu Hộ 2 phân vùng!\n\nWinPE ISO: {}\n\nBạn có chắc chắn muốn tiếp tục không?",
                                        dn, pe
                                    )
                                };
                                app.ask_confirm(
                                    tr(lang, "🚨 Xác Nhận Format USB & Tạo WinPE", "🚨 Confirm Format USB & Create WinPE"),
                                    body,
                                    tr(lang, "🚑 Xác Nhận Xóa & Tạo WinPE", "🚑 Confirm Format & Create"),
                                    true,
                                    crate::ui::dialogs::ConfirmAction::CreateDualWinPeUsb {
                                        disk_number: dn,
                                        pe_iso: pe,
                                        win_iso: win,
                                    },
                                );
                            }
                        }
                        if components::secondary_btn(
                            ui,
                            p,
                            tr(lang, "👁 Ẩn/Hiện Phân Vùng Boot", "👁 Toggle Boot Partition (0x1C)"),
                        )
                        .clicked()
                            && !app.usb_busy
                        {
                            if let Some(dn) = app.usb_disks.get(app.usb_selected_idx).map(|d| d.disk_number) {
                                if !app.ensure_admin(tr(lang, "Ẩn/Hiện phân vùng USB", "Toggle USB Partition")) {
                                    return;
                                }
                                app.usb_busy = true;
                                let tx = app.tx.clone();
                                let ctx_c = ctx.clone();
                                app.rt.spawn(async move {
                                    let tx_l = tx.clone();
                                    let ctx_l = ctx_c.clone();
                                    let (ok, msg) = usb_boot::toggle_winpe_boot_visibility(dn, move |l| {
                                        let _ = tx_l.send(AppEvent::LogLine { page: NavPage::UsbBoot, line: l });
                                        ctx_l.request_repaint();
                                    })
                                    .await;
                                    let _ = tx.send(AppEvent::TaskFinished { page: NavPage::UsbBoot, ok, message: msg });
                                    ctx_c.request_repaint();
                                });
                            }
                        }
                    });
                }
            });
        },
        |app, ui| {
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Tạo USB Boot", "📟 USB Boot Creator Console"),
                &mut app.usb_logs,
                app.usb_busy,
            );
        },
    );
}
