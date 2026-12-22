//! Hỗ trợ song ngữ Tiếng Việt (VI) / Tiếng Anh (EN) và cấu hình giao diện người dùng (`UiPrefs`).

use serde::{Deserialize, Serialize};

use crate::ui::theme::AppThemeMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppLanguage {
    Vi,
    En,
}

impl Default for AppLanguage {
    fn default() -> Self {
        AppLanguage::Vi
    }
}

/// Trả về chuỗi theo ngôn ngữ đang chọn (`Vi` hoặc `En`).
#[inline]
pub fn tr<'a>(lang: AppLanguage, vi: &'a str, en: &'a str) -> &'a str {
    match lang {
        AppLanguage::Vi => vi,
        AppLanguage::En => en,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiPrefs {
    #[serde(default)]
    pub language: AppLanguage,
    #[serde(default = "default_dark_mode")]
    pub dark_mode: bool,
    #[serde(default = "default_true")]
    pub dry_run_mode: bool,
}

fn default_dark_mode() -> bool {
    true
}
fn default_true() -> bool {
    true
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            language: AppLanguage::Vi,
            dark_mode: true,
            dry_run_mode: true,
        }
    }
}

impl UiPrefs {
    pub fn theme_mode(&self) -> AppThemeMode {
        if self.dark_mode {
            AppThemeMode::Dark
        } else {
            AppThemeMode::Light
        }
    }
}
