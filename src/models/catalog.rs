use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IsoMirror {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default = "default_speed_tag")]
    pub speed_tag: String,
}

fn default_speed_tag() -> String {
    "Mirror".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IsoCatalogItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub badge: String,
    #[serde(default)]
    pub badge_en: String,
    #[serde(default = "default_badge_color")]
    pub badge_color: String,
    #[serde(default)]
    pub title: String,
    #[serde(default = "default_arch")]
    pub architecture: String,
    #[serde(default)]
    pub size: String,
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default)]
    pub build: String,
    #[serde(default)]
    pub file_name: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub summary_en: String,
    #[serde(default)]
    pub highlights: Vec<String>,
    #[serde(default)]
    pub highlights_en: Vec<String>,
    #[serde(default)]
    pub mirrors: Vec<IsoMirror>,
}

fn default_badge_color() -> String {
    "#F59E0B".to_string()
}
fn default_arch() -> String {
    "x64".to_string()
}
fn default_lang() -> String {
    "English (US)".to_string()
}

impl IsoCatalogItem {
    pub fn badge_i18n(&self, is_en: bool) -> &str {
        if is_en && !self.badge_en.trim().is_empty() {
            &self.badge_en
        } else {
            &self.badge
        }
    }

    pub fn summary_i18n(&self, is_en: bool) -> &str {
        if is_en && !self.summary_en.trim().is_empty() {
            &self.summary_en
        } else {
            &self.summary
        }
    }

    pub fn highlights_i18n(&self, is_en: bool) -> &[String] {
        if is_en && !self.highlights_en.is_empty() {
            &self.highlights_en
        } else {
            &self.highlights
        }
    }

    pub fn specs_line(&self) -> String {
        format!(
            "Kiến trúc: {} | Dung lượng: {} | Ngôn ngữ: {}",
            self.architecture, self.size, self.language
        )
    }

    pub fn primary_mirror_url(&self) -> &str {
        self.mirrors
            .first()
            .map(|m| m.url.as_str())
            .unwrap_or("")
    }

    pub fn is_primary_local(&self) -> bool {
        Self::is_local_or_unc(self.primary_mirror_url())
    }

    pub fn is_primary_official_ms(&self) -> bool {
        Self::is_url_official_microsoft(self.primary_mirror_url())
    }

    pub fn is_local_or_unc(url: &str) -> bool {
        let s = url.trim();
        if s.starts_with(r"\\") {
            return true;
        }
        let bytes = s.as_bytes();
        bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
    }

    pub fn is_url_official_microsoft(url: &str) -> bool {
        let s = url.trim();
        if s.is_empty() {
            return false;
        }
        if s.to_ascii_lowercase().starts_with("fido://") {
            return true;
        }
        if let Ok(parsed) = url::Url::parse(s) {
            if let Some(host) = parsed.host_str() {
                let h = host.to_ascii_lowercase();
                return h == "microsoft.com"
                    || h.ends_with(".microsoft.com")
                    || h.ends_with(".msedge.net");
            }
        }
        false
    }

    pub fn source_origin_tag(&self) -> &'static str {
        if self.is_primary_local() {
            "💾 Nội Bộ / NAS"
        } else if self.is_primary_official_ms() {
            "✓ Chính Chủ MS"
        } else {
            "⚠ Ngoài MS (Cộng đồng)"
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default)]
    pub category_en: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub description_en: String,
    #[serde(default = "default_install_method")]
    pub install_method: String,
    #[serde(default)]
    pub winget_id: String,
    #[serde(default)]
    pub direct_url: String,
    #[serde(default = "default_silent_args")]
    pub silent_args: String,
    #[serde(default)]
    pub is_zip_portable: bool,
    #[serde(default)]
    pub portable_exe_name: String,
    #[serde(default)]
    pub detect_keywords: Vec<String>,
    #[serde(default)]
    pub combos: Vec<String>,
    #[serde(default)]
    pub is_selected: bool,
    #[serde(default)]
    pub is_default_preset: bool,
    #[serde(skip)]
    pub is_installed: bool,
}

fn default_category() -> String {
    "Tiện ích".to_string()
}
fn default_install_method() -> String {
    "winget".to_string()
}
fn default_silent_args() -> String {
    "/S".to_string()
}

impl SoftwareItem {
    pub fn category_i18n(&self, is_en: bool) -> &str {
        if is_en && !self.category_en.trim().is_empty() {
            &self.category_en
        } else {
            &self.category
        }
    }

    pub fn description_i18n(&self, is_en: bool) -> &str {
        if is_en && !self.description_en.trim().is_empty() {
            &self.description_en
        } else {
            &self.description
        }
    }

    pub fn method_badge(&self) -> String {
        if self.install_method.eq_ignore_ascii_case("office-img") {
            "OFFICE IMG · MS CDN".to_string()
        } else if self.install_method.eq_ignore_ascii_case("office-odt") {
            "MICROSOFT ODT · CDN".to_string()
        } else if self.install_method.eq_ignore_ascii_case("winget")
            && !self.winget_id.trim().is_empty()
        {
            format!("WINGET · {}", self.winget_id)
        } else if self.is_zip_portable {
            "PORTABLE ZIP".to_string()
        } else {
            "DIRECT URL".to_string()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct OptimizerOptions {
    pub enable_dot_net35: bool,
    pub enable_legacy_components: bool,
    pub enable_smb1: bool,
    pub enable_network_sharing: bool,
    pub show_this_pc_desktop: bool,
    pub show_file_extensions: bool,
    pub disable_cortana: bool,
    pub disable_copilot_and_bing: bool,
    pub hide_meet_people_teams: bool,
    pub disable_start_suggestions: bool,
    pub disable_uac: bool,
    pub skip_edge_first_run: bool,
    pub disable_auto_windows_update: bool,
    pub disable_windows_defender: bool,
    pub disable_news_and_interests: bool,
    pub disable_widgets: bool,
    pub disable_notifications: bool,
    pub remove_one_drive: bool,
    pub disable_windows_spotlight: bool,
}

impl Default for OptimizerOptions {
    fn default() -> Self {
        Self {
            enable_dot_net35: true,
            enable_legacy_components: true,
            enable_smb1: true,
            enable_network_sharing: true,
            show_this_pc_desktop: true,
            show_file_extensions: true,
            disable_cortana: true,
            disable_copilot_and_bing: true,
            hide_meet_people_teams: true,
            disable_start_suggestions: true,
            disable_uac: true,
            skip_edge_first_run: true,
            disable_auto_windows_update: true,
            disable_windows_defender: false,
            disable_news_and_interests: true,
            disable_widgets: true,
            disable_notifications: true,
            remove_one_drive: true,
            disable_windows_spotlight: false,
        }
    }
}

impl OptimizerOptions {
    pub fn apply_default_preset(&mut self) {
        *self = Self::default();
    }

    pub fn set_all(&mut self, value: bool) {
        self.enable_dot_net35 = value;
        self.enable_legacy_components = value;
        self.enable_smb1 = value;
        self.enable_network_sharing = value;
        self.show_this_pc_desktop = value;
        self.show_file_extensions = value;
        self.disable_cortana = value;
        self.disable_copilot_and_bing = value;
        self.hide_meet_people_teams = value;
        self.disable_start_suggestions = value;
        self.disable_uac = value;
        self.skip_edge_first_run = value;
        self.disable_auto_windows_update = value;
        self.disable_windows_defender = value;
        self.disable_news_and_interests = value;
        self.disable_widgets = value;
        self.disable_notifications = value;
        self.remove_one_drive = value;
        self.disable_windows_spotlight = value;
    }

    pub fn count_enabled(&self) -> usize {
        [
            self.enable_dot_net35,
            self.enable_legacy_components,
            self.enable_smb1,
            self.enable_network_sharing,
            self.show_this_pc_desktop,
            self.show_file_extensions,
            self.disable_cortana,
            self.disable_copilot_and_bing,
            self.hide_meet_people_teams,
            self.disable_start_suggestions,
            self.disable_uac,
            self.skip_edge_first_run,
            self.disable_auto_windows_update,
            self.disable_windows_defender,
            self.disable_news_and_interests,
            self.disable_widgets,
            self.disable_notifications,
            self.remove_one_drive,
            self.disable_windows_spotlight,
        ]
        .into_iter()
        .filter(|&x| x)
        .count()
    }
}
