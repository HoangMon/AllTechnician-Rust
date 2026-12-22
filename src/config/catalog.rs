use std::fs;
use std::path::{Path, PathBuf};

use crate::models::{BrandingConfig, IsoCatalogItem, OptimizerOptions, SoftwareItem};
use crate::ui::i18n::UiPrefs;

const EMBEDDED_BRANDING: &str = include_str!("../../data/branding.json");
const EMBEDDED_ISO_CATALOG: &str = include_str!("../../data/iso_catalog.json");
const EMBEDDED_SOFTWARE_CATALOG: &str = include_str!("../../data/software_catalog.json");

/// Quản lý nạp/lưu cấu hình thương hiệu, danh mục ISO, danh mục phần mềm và tùy chọn tối ưu.
/// Tương thích hoàn toàn định dạng JSON với bản C# gốc, ưu tiên file ngoài cạnh `.exe`,
/// tự động fallback về JSON nhúng sẵn trong binary nếu chạy standalone 1 file `.exe`.
pub struct CatalogStore {
    base_dir: PathBuf,
}

impl CatalogStore {
    pub fn new() -> Self {
        let base_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));
        Self { base_dir }
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn config_dir(&self) -> PathBuf {
        self.base_dir.join("Config")
    }

    pub fn data_dir(&self) -> PathBuf {
        self.base_dir.join("Data")
    }

    pub fn tools_dir(&self) -> PathBuf {
        self.base_dir.join("Tools")
    }

    pub fn load_branding(&self) -> BrandingConfig {
        let external = self.config_dir().join("branding.json");
        if let Ok(text) = fs::read_to_string(&external) {
            if let Ok(cfg) = serde_json::from_str::<BrandingConfig>(text.trim_start_matches('\u{feff}')) {
                return cfg;
            }
        }
        serde_json::from_str(EMBEDDED_BRANDING.trim_start_matches('\u{feff}')).unwrap_or_default()
    }

    pub fn load_optimizer_options(&self) -> OptimizerOptions {
        let external = self.config_dir().join("optimizer_prefs.json");
        if let Ok(text) = fs::read_to_string(&external) {
            if let Ok(opt) = serde_json::from_str::<OptimizerOptions>(text.trim_start_matches('\u{feff}')) {
                return opt;
            }
        }
        OptimizerOptions::default()
    }

    pub fn save_optimizer_options(&self, options: &OptimizerOptions) -> anyhow::Result<()> {
        let dir = self.config_dir();
        fs::create_dir_all(&dir)?;
        let json = serde_json::to_string_pretty(options)?;
        fs::write(dir.join("optimizer_prefs.json"), json)?;
        Ok(())
    }

    pub fn load_iso_catalog(&self) -> Vec<IsoCatalogItem> {
        let external = self.data_dir().join("iso_catalog.json");
        if let Ok(text) = fs::read_to_string(&external) {
            if let Ok(items) = serde_json::from_str::<Vec<IsoCatalogItem>>(text.trim_start_matches('\u{feff}')) {
                if !items.is_empty() {
                    return items;
                }
            }
        }
        serde_json::from_str(EMBEDDED_ISO_CATALOG.trim_start_matches('\u{feff}')).unwrap_or_default()
    }

    pub fn save_iso_catalog(&self, items: &[IsoCatalogItem]) -> anyhow::Result<()> {
        let dir = self.data_dir();
        fs::create_dir_all(&dir)?;
        let json = serde_json::to_string_pretty(items)?;
        fs::write(dir.join("iso_catalog.json"), json)?;
        Ok(())
    }

    pub fn load_software_catalog(&self) -> Vec<SoftwareItem> {
        let external = self.data_dir().join("software_catalog.json");
        if let Ok(text) = fs::read_to_string(&external) {
            if let Ok(items) = serde_json::from_str::<Vec<SoftwareItem>>(text.trim_start_matches('\u{feff}')) {
                if !items.is_empty() {
                    return items;
                }
            }
        }
        serde_json::from_str(EMBEDDED_SOFTWARE_CATALOG.trim_start_matches('\u{feff}')).unwrap_or_default()
    }

    pub fn save_software_catalog(&self, items: &[SoftwareItem]) -> anyhow::Result<()> {
        let dir = self.data_dir();
        fs::create_dir_all(&dir)?;
        let json = serde_json::to_string_pretty(items)?;
        fs::write(dir.join("software_catalog.json"), json)?;
        Ok(())
    }

    pub fn load_ui_prefs(&self) -> UiPrefs {
        let external = self.config_dir().join("ui_prefs.json");
        if let Ok(text) = fs::read_to_string(&external) {
            if let Ok(prefs) = serde_json::from_str::<UiPrefs>(text.trim_start_matches('\u{feff}')) {
                return prefs;
            }
        }
        UiPrefs::default()
    }

    pub fn save_ui_prefs(&self, prefs: &UiPrefs) -> anyhow::Result<()> {
        let dir = self.config_dir();
        fs::create_dir_all(&dir)?;
        let json = serde_json::to_string_pretty(prefs)?;
        fs::write(dir.join("ui_prefs.json"), json)?;
        Ok(())
    }
}
