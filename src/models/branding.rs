use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandingConfig {
    #[serde(default = "default_app_title")]
    pub app_title: String,
    #[serde(default = "default_brand_badge")]
    pub brand_badge: String,
    #[serde(default = "default_hero_title")]
    pub hero_title: String,
    #[serde(default = "default_hero_accent")]
    pub hero_accent: String,
    #[serde(default = "default_hero_subtitle")]
    pub hero_subtitle: String,
    #[serde(default = "default_preset_name")]
    pub preset_name: String,
    #[serde(default = "default_download_folder")]
    pub default_download_folder: String,
    #[serde(default = "default_staging_folder")]
    pub default_staging_folder_name: String,
    #[serde(default = "default_true")]
    pub default_dry_run_mode: bool,
    #[serde(default = "default_author")]
    pub author: String,
    #[serde(default = "default_github")]
    pub github: String,
    #[serde(default = "default_hotline")]
    pub hotline: String,
    #[serde(default = "default_email")]
    pub email: String,
}

fn default_app_title() -> String {
    "AllTechnician".to_string()
}
fn default_brand_badge() -> String {
    "OPEN SOURCE".to_string()
}
fn default_hero_title() -> String {
    "All".to_string()
}
fn default_hero_accent() -> String {
    "Technician".to_string()
}
fn default_hero_subtitle() -> String {
    "Cài lại Windows sạch trực tiếp từ ổ cứng chuẩn WinToHDD · Tự động Backup Driver · Chèn autounattend.xml · Cài phần mềm".to_string()
}
fn default_preset_name() -> String {
    "Mặc định chuẩn AllTechnician".to_string()
}
fn default_download_folder() -> String {
    "AllTechnician_ISO_Downloads".to_string()
}
fn default_staging_folder() -> String {
    "AutoWin_BFOS".to_string()
}
fn default_true() -> bool {
    true
}
fn default_author() -> String {
    "Tuấn Minh".to_string()
}
fn default_github() -> String {
    "https://github.com/HoangMon".to_string()
}
fn default_hotline() -> String {
    "0336259175".to_string()
}
fn default_email() -> String {
    "Pigger0512@gmail.com".to_string()
}

impl Default for BrandingConfig {
    fn default() -> Self {
        Self {
            app_title: default_app_title(),
            brand_badge: default_brand_badge(),
            hero_title: default_hero_title(),
            hero_accent: default_hero_accent(),
            hero_subtitle: default_hero_subtitle(),
            preset_name: default_preset_name(),
            default_download_folder: default_download_folder(),
            default_staging_folder_name: default_staging_folder(),
            default_dry_run_mode: true,
            author: default_author(),
            github: default_github(),
            hotline: default_hotline(),
            email: default_email(),
        }
    }
}
