//! Hệ thống thành phần UI & bố cục đồng bộ, cân bằng khung và chống tràn / chèn lên nhau.

use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Shadow, Stroke, Ui, Vec2};

use crate::ui::i18n::{tr, AppLanguage};
use crate::ui::theme::ThemePalette;

/// Khung thẻ **Modern Minimalist**: nền phẳng sạch, viền hairline `1px`, bo góc `12px`, đệm thoáng `16px`.
pub fn card(ui: &mut Ui, p: &ThemePalette, add_contents: impl FnOnce(&mut Ui)) {
    Frame::NONE
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0_f32, p.card_border))
        .corner_radius(CornerRadius::same(12))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: p.glass_shadow,
        })
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

/// Khung thẻ tối giản có chiều cao tối thiểu cố định giúp các thẻ trong cùng một hàng cao đều nhau 100%.
pub fn uniform_card(
    ui: &mut Ui,
    p: &ThemePalette,
    min_height: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    Frame::NONE
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0_f32, p.card_border))
        .corner_radius(CornerRadius::same(12))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: p.glass_shadow,
        })
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_size(Vec2::new(ui.available_width(), min_height));
            ui.set_max_width(ui.available_width());
            add_contents(ui);
        });
}

/// Chia 2 cột có rãnh ngăn (`gap = 14px`), giới hạn vùng cắt (`clip_rect`) và tự co giãn đồng đều,
/// triệt tiêu hoàn toàn hiện tượng nội dung cột trái tràn đè sang cột phải.
pub fn split_two_pane<T>(
    ui: &mut Ui,
    state: &mut T,
    left_ratio: f32,
    left_id: &str,
    left_fn: impl FnOnce(&mut T, &mut Ui),
    right_fn: impl FnOnce(&mut T, &mut Ui),
) {
    let gap = 14.0_f32;
    let avail = ui.available_size();
    let total_w = avail.x.max(400.0);
    let pane_h = avail.y.max(260.0);
    let left_w = ((total_w - gap) * left_ratio.clamp(0.3, 0.7)).floor();
    let right_w = (total_w - gap - left_w).max(200.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        // Cột trái (có ScrollArea độc lập và clip_rect chặt)
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, pane_h),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_clip_rect(ui.max_rect());
                egui::ScrollArea::vertical()
                    .id_salt(left_id)
                    .auto_shrink([false, false])
                    .max_width(left_w)
                    .max_height(pane_h)
                    .show(ui, |ui| {
                        ui.set_width((left_w - 10.0).max(160.0));
                        left_fn(state, ui);
                    });
            },
        );

        // Cột phải (cố định chiều cao đúng bằng pane_h, không bao giờ tràn đáy)
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, pane_h),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_clip_rect(ui.max_rect());
                ui.set_min_size(Vec2::new(right_w, pane_h));
                ui.set_max_size(Vec2::new(right_w, pane_h));
                right_fn(state, ui);
            },
        );
    });
}

/// Chia N cột đều nhau tuyệt đối với khoảng cách `gap = 12px` cố định.
pub fn equal_grid_row(ui: &mut Ui, count: usize, gap: f32, mut render_col: impl FnMut(usize, &mut Ui)) {
    if count == 0 {
        return;
    }
    let avail_w = ui.available_width();
    let col_w = ((avail_w - gap * (count.saturating_sub(1) as f32)) / count as f32).max(120.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for i in 0..count {
            ui.allocate_ui_with_layout(
                Vec2::new(col_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(col_w);
                    render_col(i, ui);
                },
            );
        }
    });
}

/// Ô nhập đường dẫn + nút chọn file/thư mục đặt bên phải trước (`right_to_left`),
/// đảm bảo ô nhập luôn chiếm chính xác 100% phần rộng còn lại, không bao giờ bị tràn khung.
pub fn path_picker_row(
    ui: &mut Ui,
    p: &ThemePalette,
    value: &mut String,
    hint: &str,
    btn_label: &str,
) -> bool {
    let mut clicked = false;
    let avail_w = ui.available_width();
    ui.allocate_ui_with_layout(
        Vec2::new(avail_w, 30.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            if secondary_btn(ui, p, btn_label).clicked() {
                clicked = true;
            }
            let w = ui.available_width().max(80.0);
            ui.add_sized(
                [w, 30.0],
                egui::TextEdit::singleline(value).hint_text(hint),
            );
        },
    );
    clicked
}

pub fn badge(ui: &mut Ui, text: &str, bg: Color32, fg: Color32) {
    Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(fg).strong().size(11.0));
        });
}

pub fn page_header(ui: &mut Ui, p: &ThemePalette, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).color(p.text_primary).strong().size(20.5));
    ui.add_space(2.0);
    ui.add(
        egui::Label::new(RichText::new(subtitle).color(p.text_muted).size(12.5))
            .wrap(),
    );
    ui.add_space(10.0);
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [egui::pos2(r.left(), r.top()), egui::pos2(r.right(), r.top())],
        Stroke::new(1.0_f32, p.section_divider),
    );
    ui.add_space(14.0);
}

pub fn section_title(ui: &mut Ui, p: &ThemePalette, title: &str) {
    ui.label(RichText::new(title).color(p.text_primary).strong().size(14.0));
    ui.add_space(6.0);
    let r = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [egui::pos2(r.left(), r.top()), egui::pos2(r.right(), r.top())],
        Stroke::new(1.0_f32, p.section_divider),
    );
    ui.add_space(8.0);
}

pub fn styled_button(ui: &mut Ui, label: &str, bg: Color32, fg: Color32) -> egui::Response {
    let btn = egui::Button::new(RichText::new(label).color(fg).strong().size(12.2))
        .fill(bg)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(0.0, 32.0));
    ui.add(btn)
}

pub fn primary_btn(ui: &mut Ui, p: &ThemePalette, label: &str) -> egui::Response {
    styled_button(ui, label, p.primary_bg, p.primary_fg)
}

pub fn success_btn(ui: &mut Ui, p: &ThemePalette, label: &str) -> egui::Response {
    styled_button(ui, label, p.success_bg, p.success_fg)
}

pub fn warning_btn(ui: &mut Ui, p: &ThemePalette, label: &str) -> egui::Response {
    styled_button(ui, label, p.warning_bg, p.warning_fg)
}

pub fn danger_btn(ui: &mut Ui, p: &ThemePalette, label: &str) -> egui::Response {
    styled_button(ui, label, p.danger_bg, p.danger_fg)
}

pub fn secondary_btn(ui: &mut Ui, p: &ThemePalette, label: &str) -> egui::Response {
    let btn = egui::Button::new(RichText::new(label).color(p.secondary_fg).strong().size(12.0))
        .fill(p.secondary_bg)
        .stroke(Stroke::new(1.0_f32, p.secondary_border))
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(0.0, 32.0));
    ui.add(btn)
}

/// Dòng thẻ có nút hành động bên phải và tiêu đề + mô tả tự xuống dòng bên trái — không bao giờ đè chữ.
pub fn action_item_card(
    ui: &mut Ui,
    p: &ThemePalette,
    title: &str,
    description: &str,
    btn_label: &str,
) -> bool {
    let mut clicked = false;
    card(ui, p, |ui| {
        let avail_w = ui.available_width();
        ui.allocate_ui_with_layout(
            Vec2::new(avail_w, 0.0),
            Layout::right_to_left(Align::Min),
            |ui| {
                if primary_btn(ui, p, btn_label).clicked() {
                    clicked = true;
                }
                ui.add_space(8.0);
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.set_width(ui.available_width().max(80.0));
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .color(p.text_primary)
                                .strong()
                                .size(13.0),
                        )
                        .wrap(),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(description).color(p.text_muted).size(11.5),
                        )
                        .wrap(),
                    );
                });
            },
        );
    });
    clicked
}

/// Bảng Console nhật ký đồng bộ, tự khớp chiều cao cột phải và không bao giờ tràn khung.
pub fn console_panel(
    ui: &mut Ui,
    p: &ThemePalette,
    title: &str,
    logs: &mut Vec<String>,
    is_busy: bool,
) {
    console_panel_i18n(ui, p, AppLanguage::Vi, title, logs, is_busy);
}

pub fn console_panel_i18n(
    ui: &mut Ui,
    p: &ThemePalette,
    lang: AppLanguage,
    title: &str,
    logs: &mut Vec<String>,
    is_busy: bool,
) {
    let outer_h = ui.available_height().max(220.0);
    Frame::NONE
        .fill(p.console_outer_bg)
        .stroke(Stroke::new(1.0_f32, p.console_border))
        .corner_radius(CornerRadius::same(12))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: p.glass_shadow,
        })
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height((outer_h - 28.0).max(180.0));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(title)
                        .color(p.text_primary)
                        .strong()
                        .size(13.5),
                );
                if is_busy {
                    ui.spinner();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_btn(ui, p, tr(lang, "Xóa", "Clear")).clicked() {
                        logs.clear();
                    }
                    if secondary_btn(ui, p, "Copy").clicked() {
                        let text = logs.join("\n");
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(text);
                        }
                    }
                });
            });
            ui.add_space(8.0);
            let inner_h = (ui.available_height() - 4.0).max(140.0);
            Frame::NONE
                .fill(p.console_inner_bg)
                .stroke(Stroke::new(1.0_f32, p.console_border))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .id_salt(title)
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .max_height((inner_h - 20.0).max(120.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if logs.is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(tr(
                                            lang,
                                            "Sẵn sàng. Nhật ký thực thi thời gian thực sẽ hiển thị tại đây...",
                                            "Ready. Real-time execution logs will appear here...",
                                        ))
                                        .color(Color32::from_rgb(0x64, 0x74, 0x8B))
                                        .monospace()
                                        .size(11.8),
                                    )
                                    .wrap(),
                                );
                            } else {
                                for line in logs.iter() {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(line)
                                                .color(p.console_text)
                                                .monospace()
                                                .size(11.6),
                                        )
                                        .wrap(),
                                    );
                                }
                            }
                        });
                });
        });
}
