//! Màn hình 9: Sửa Lỗi Windows (24 Tác Vụ Sửa Chữa & Gỡ App Rác 1-Click — Song ngữ VI/EN).

use egui::{Context, RichText, Ui};

use crate::app::AllTechnicianApp;
use crate::services::windows_repair::REPAIR_TASKS;
use crate::ui::components;
use crate::ui::i18n::tr;
use crate::ui::theme::ThemePalette;

pub fn render(app: &mut AllTechnicianApp, ui: &mut Ui, _ctx: &Context, p: &ThemePalette) {
    let lang = app.lang;
    components::page_header(
        ui,
        p,
        tr(
            lang,
            "🛠 Sửa Lỗi Windows (24 Tác Vụ Kỹ Thuật 1-Click)",
            "🛠 Windows Repair Toolkit (24 One-Click System Fixes)",
        ),
        tr(
            lang,
            "Sửa mạng, Store, âm thanh, USB Token chữ ký số, SFC/DISM, gỡ sạch 360 / WPS / Opera, chặn IFEO & dọn Windows.old.",
            "Repair networking, Store, audio, USB Token TLS 1.2, SFC/DISM, deep-remove 360/WPS/Opera, block bloatware via IFEO & delete Windows.old.",
        ),
    );

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(tr(lang, "🔍 Lọc nhanh tác vụ:", "🔍 Filter tasks:"))
                .color(p.text_secondary)
                .strong(),
        );
        ui.add(
            egui::TextEdit::singleline(&mut app.repair_search)
                .hint_text(tr(
                    lang,
                    "VD: mạng, store, 360, wps, sfc, token...",
                    "e.g. network, store, 360, wps, sfc, token...",
                ))
                .desired_width(320.0),
        );
    });
    ui.add_space(10.0);

    let q = app.repair_search.to_ascii_lowercase();
    components::split_two_pane(
        ui,
        app,
        0.56,
        "repair_list",
        |app, ui| {
            let mut last_cat = "";
            for task in REPAIR_TASKS {
                let cat = tr(lang, task.category, task.category_en);
                let title = tr(lang, task.title, task.title_en);
                let desc = tr(lang, task.description, task.description_en);

                if !q.is_empty()
                    && !title.to_ascii_lowercase().contains(&q)
                    && !desc.to_ascii_lowercase().contains(&q)
                    && !cat.to_ascii_lowercase().contains(&q)
                    && !task.title.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                if cat != last_cat {
                    if !last_cat.is_empty() {
                        ui.add_space(6.0);
                    }
                    ui.label(RichText::new(cat).color(p.accent_cyan).strong().size(12.2));
                    ui.add_space(4.0);
                    last_cat = cat;
                }
                if components::action_item_card(
                    ui,
                    p,
                    title,
                    desc,
                    tr(lang, "▶ Chạy", "▶ Run"),
                ) && !app.repair_busy
                {
                    if !app.ensure_admin(title) {
                        return;
                    }
                    let body = if lang == crate::ui::i18n::AppLanguage::En {
                        format!(
                            "You are about to run a Windows system repair task:\n\n• {}\n• {}\n\nThis will modify Windows system settings/services. Do you want to proceed?",
                            title, desc
                        )
                    } else {
                        format!(
                            "Bạn sắp chạy tác vụ can thiệp hệ thống Windows:\n\n• {}\n• {}\n\nTác vụ này sẽ thay đổi cấu hình/dịch vụ Windows. Bạn có chắc chắn muốn thực thi không?",
                            title, desc
                        )
                    };
                    app.ask_confirm(
                        tr(lang, "⚠ Xác Nhận Chạy Tác Vụ Sửa Lỗi", "⚠ Confirm System Repair Task"),
                        body,
                        tr(lang, "▶ Xác Nhận Chạy", "▶ Confirm Run"),
                        false,
                        crate::ui::dialogs::ConfirmAction::RunWindowsRepair {
                            key: task.key,
                            title: title.to_string(),
                        },
                    );
                }
                ui.add_space(6.0);
            }
        },
        |app, ui| {
            components::console_panel_i18n(
                ui,
                p,
                lang,
                tr(lang, "📟 Nhật Ký Sửa Lỗi Hệ Thống Windows", "📟 Windows Repair Console"),
                &mut app.repair_logs,
                app.repair_busy,
            );
        },
    );
}
