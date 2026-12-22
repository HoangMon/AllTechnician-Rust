//! Hộp thoại Modal song ngữ (VI / EN) đồng bộ theo `ThemePalette`.

use egui::{Context, RichText, Window};

use crate::services::win32_native;
use crate::ui::components;
use crate::ui::i18n::{tr, AppLanguage};
use crate::ui::theme::ThemePalette;

#[derive(Debug, Clone)]
pub enum ConfirmAction {
    EnableRealMode,
    RunReinstallRealMode,
    RunOptimizer,
    SplitPartition {
        drive_letter: String,
        split_gb: i32,
        label: String,
    },
    DeletePartition {
        drive_letter: String,
        auto_merge: bool,
    },
    CreateWindowsUsb {
        disk_number: i32,
        iso_path: String,
        use_fat32_gpt: bool,
    },
    CreateDualWinPeUsb {
        disk_number: i32,
        pe_iso: String,
        win_iso: String,
    },
    CleanKmsAndCrack,
    EnableBitLocker {
        drive_letter: String,
    },
    DisableBitLocker {
        drive_letter: String,
    },
    RunWindowsRepair {
        key: &'static str,
        title: String,
    },
}

#[derive(Debug, Clone)]
pub enum ActiveDialog {
    Message {
        title: String,
        body: String,
        is_error: bool,
    },
    Confirm {
        title: String,
        body: String,
        confirm_label: String,
        is_danger: bool,
        action: ConfirmAction,
    },
    ScriptPreview {
        title: String,
        content: String,
    },
    Win11Tpm {
        has_tpm20: bool,
        secure_boot: bool,
        ram_gb: f64,
        selected_bypass: bool,
    },
    IntelRst,
    LanCred {
        server: String,
        user: String,
        pass: String,
    },
    LocalPort {
        unc_path: String,
    },
}

pub enum DialogAction {
    None,
    Close,
    Confirmed(ConfirmAction),
    ApplyWin11Bypass(bool),
    SaveLanCred(String, String, String),
    CreateLocalPort(String),
}

pub fn show_dialog(
    ctx: &Context,
    p: &ThemePalette,
    lang: AppLanguage,
    dialog: &mut ActiveDialog,
) -> DialogAction {
    let mut action = DialogAction::None;

    match dialog {
        ActiveDialog::Message {
            title,
            body,
            is_error,
        } => {
            let accent = if *is_error { p.danger_bg } else { p.primary_bg };
            Window::new(RichText::new(title.as_str()).color(accent).strong())
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .default_width(480.0)
                .show(ctx, |ui| {
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(RichText::new(body.as_str()).color(p.text_primary).size(13.0))
                            .wrap(),
                    );
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if components::primary_btn(ui, p, tr(lang, "Đóng", "Close")).clicked() {
                            action = DialogAction::Close;
                        }
                        if *is_error
                            && components::secondary_btn(
                                ui,
                                p,
                                tr(lang, "📋 Copy nội dung lỗi", "📋 Copy Error Details"),
                            )
                            .clicked()
                        {
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                let _ = cb.set_text(body.clone());
                            }
                        }
                    });
                });
        }

        ActiveDialog::Confirm {
            title,
            body,
            confirm_label,
            is_danger,
            action: confirm_act,
        } => {
            let accent = if *is_danger { p.danger_bg } else { p.warning_bg };
            Window::new(RichText::new(title.as_str()).color(accent).strong())
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .default_width(500.0)
                .show(ctx, |ui| {
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(body.as_str()).color(p.text_primary).size(13.0),
                        )
                        .wrap(),
                    );
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        let confirmed = if *is_danger {
                            components::danger_btn(ui, p, confirm_label).clicked()
                        } else {
                            components::warning_btn(ui, p, confirm_label).clicked()
                        };
                        if confirmed {
                            action = DialogAction::Confirmed(confirm_act.clone());
                        }
                        if components::secondary_btn(ui, p, tr(lang, "Hủy bỏ", "Cancel")).clicked()
                        {
                            action = DialogAction::Close;
                        }
                    });
                });
        }

        ActiveDialog::ScriptPreview { title, content } => {
            Window::new(RichText::new(title.as_str()).color(p.accent_cyan).strong())
                .collapsible(false)
                .resizable(true)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .default_size([760.0, 520.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::both().max_height(430.0).show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut content.as_str())
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY),
                        );
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if components::success_btn(ui, p, tr(lang, "📋 Copy Script", "📋 Copy Script")).clicked() {
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                let _ = cb.set_text(content.clone());
                            }
                        }
                        if components::secondary_btn(ui, p, tr(lang, "Đóng", "Close")).clicked() {
                            action = DialogAction::Close;
                        }
                    });
                });
        }

        ActiveDialog::Win11Tpm {
            has_tpm20,
            secure_boot,
            ram_gb,
            selected_bypass,
        } => {
            Window::new(
                RichText::new(tr(
                    lang,
                    "🛡 Cấu Hình Yêu Cầu Windows 11 (TPM 2.0 / Secure Boot)",
                    "🛡 Windows 11 Requirements (TPM 2.0 / Secure Boot)",
                ))
                .color(p.accent_cyan)
                .strong(),
            )
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(540.0)
            .show(ctx, |ui| {
                ui.add(
                    egui::Label::new(format!(
                        "{}: TPM 2.0: {}  ·  Secure Boot: {}  ·  RAM: {:.1} GB",
                        tr(lang, "Phần cứng hiện tại", "Current Hardware"),
                        if *has_tpm20 { tr(lang, "✓ Có", "✓ Present") } else { tr(lang, "✗ Không", "✗ Missing") },
                        if *secure_boot { tr(lang, "✓ Đang bật", "✓ Enabled") } else { tr(lang, "✗ Đang tắt", "✗ Disabled") },
                        *ram_gb
                    ))
                    .wrap(),
                );
                ui.add_space(10.0);
                ui.radio_value(
                    selected_bypass,
                    true,
                    tr(
                        lang,
                        "⚡ Bật Bypass TPM 2.0 / Secure Boot / RAM (Khuyên dùng — cài được mọi máy)",
                        "⚡ Enable Bypass TPM 2.0 / Secure Boot / RAM (Recommended — works on any PC)",
                    ),
                );
                ui.radio_value(
                    selected_bypass,
                    false,
                    tr(
                        lang,
                        "✓ Giữ chuẩn Microsoft (Không Bypass — dành cho máy đạt chuẩn Win 11)",
                        "✓ Keep Microsoft Standard (No Bypass — for Win 11 compliant PCs)",
                    ),
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if components::success_btn(ui, p, tr(lang, "✓ Xác Nhận", "✓ Confirm")).clicked() {
                        action = DialogAction::ApplyWin11Bypass(*selected_bypass);
                    }
                    if components::secondary_btn(ui, p, tr(lang, "Hủy", "Cancel")).clicked() {
                        action = DialogAction::Close;
                    }
                });
            });
        }

        ActiveDialog::IntelRst => {
            Window::new(
                RichText::new(tr(
                    lang,
                    "💾 Hỗ Trợ Driver Intel RST / VMD (Gen 11–15 / Ultra)",
                    "💾 Intel RST / VMD Driver Support (Gen 11–15 / Ultra)",
                ))
                .color(p.accent_cyan)
                .strong(),
            )
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(540.0)
            .show(ctx, |ui| {
                ui.add(
                    egui::Label::new(tr(
                        lang,
                        "Laptop Intel Gen 11–15 (Core Ultra) bật VMD cần bơm driver Intel RST (.inf) vào WinPE để nhận ổ cứng NVMe khi cài Windows.",
                        "Intel 11th–15th Gen (Core Ultra) laptops with VMD enabled require injecting Intel RST (.inf) drivers into WinPE to detect NVMe drives during installation.",
                    ))
                    .wrap(),
                );
                ui.add_space(8.0);
                if components::primary_btn(
                    ui,
                    p,
                    tr(lang, "🌐 Mở trang tải Intel RST chính hãng", "🌐 Open Official Intel RST Download Page"),
                )
                .clicked()
                {
                    win32_native::open_shell_target(
                        "https://www.intel.com/content/www/us/en/download/720755/intel-rapid-storage-technology-driver-installation-software-with-intel-optane-memory-11th-up-to-13th-gen-platforms.html",
                    );
                }
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(tr(
                            lang,
                            "Mẹo: Sau khi tải SetupRST.exe, chạy `SetupRST.exe -extractdrivers C:\\RST_Drivers` rồi chọn thư mục đó ở mục 'Driver bổ sung' trong màn hình Cài Win 1-Click.",
                            "Tip: After downloading SetupRST.exe, run `SetupRST.exe -extractdrivers C:\\RST_Drivers` and select that folder under 'Extra Drivers' in 1-Click Reinstall.",
                        ))
                        .color(p.text_muted)
                        .size(12.0),
                    )
                    .wrap(),
                );
                ui.add_space(12.0);
                if components::secondary_btn(ui, p, tr(lang, "Đóng", "Close")).clicked() {
                    action = DialogAction::Close;
                }
            });
        }

        ActiveDialog::LanCred { server, user, pass } => {
            Window::new(tr(
                lang,
                "🔑 Lưu Mật Khẩu Kết Nối Máy In LAN (cmdkey)",
                "🔑 Save LAN Printer Credentials (cmdkey)",
            ))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(430.0)
            .show(ctx, |ui| {
                ui.label(tr(
                    lang,
                    "IP hoặc Tên máy chủ chia sẻ máy in (VD: 192.168.1.10):",
                    "Printer host IP or Computer Name (e.g. 192.168.1.10):",
                ));
                ui.add(egui::TextEdit::singleline(server).desired_width(f32::INFINITY));
                ui.add_space(6.0);
                ui.label(tr(
                    lang,
                    "Tên đăng nhập (VD: PrintShare hoặc Guest):",
                    "Username (e.g. PrintShare or Guest):",
                ));
                ui.add(egui::TextEdit::singleline(user).desired_width(f32::INFINITY));
                ui.add_space(6.0);
                ui.label(tr(lang, "Mật khẩu:", "Password:"));
                ui.add(egui::TextEdit::singleline(pass).password(true).desired_width(f32::INFINITY));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if components::success_btn(ui, p, tr(lang, "✓ Lưu Credential", "✓ Save Credential")).clicked() {
                        action = DialogAction::SaveLanCred(server.clone(), user.clone(), pass.clone());
                    }
                    if components::secondary_btn(ui, p, tr(lang, "Hủy", "Cancel")).clicked() {
                        action = DialogAction::Close;
                    }
                });
            });
        }

        ActiveDialog::LocalPort { unc_path } => {
            Window::new(tr(
                lang,
                "🔌 Tạo Local Port UNC (Vượt lỗi 0x11b / 0x709)",
                "🔌 Create UNC Local Port (Bypass 0x11b / 0x709)",
            ))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(450.0)
            .show(ctx, |ui| {
                ui.label(tr(
                    lang,
                    r"Nhập đường dẫn máy in mạng (VD: \\192.168.1.10\Canon2900):",
                    r"Enter shared network printer path (e.g. \\192.168.1.10\Canon2900):",
                ));
                ui.add(egui::TextEdit::singleline(unc_path).desired_width(f32::INFINITY));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if components::success_btn(ui, p, tr(lang, "✓ Tạo Cổng Local Port", "✓ Create Local Port")).clicked() {
                        action = DialogAction::CreateLocalPort(unc_path.clone());
                    }
                    if components::secondary_btn(ui, p, tr(lang, "Hủy", "Cancel")).clicked() {
                        action = DialogAction::Close;
                    }
                });
            });
        }
    }

    action
}
