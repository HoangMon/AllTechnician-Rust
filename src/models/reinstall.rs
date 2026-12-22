#[derive(Debug, Clone)]
pub struct WimImageEdition {
    pub index: i32,
    pub name: String,
    pub description: String,
    pub size_display: String,
    pub architecture: String,
}

impl WimImageEdition {
    pub fn display_title(&self) -> String {
        if self.size_display.trim().is_empty() {
            format!("[{}] {} ({})", self.index, self.name, self.architecture)
        } else {
            format!(
                "[{}] {} ({} · {})",
                self.index, self.name, self.architecture, self.size_display
            )
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReinstallPlan {
    pub source_image_path: String,
    pub image_index: i32,
    pub image_name: String,
    pub image_architecture: String,
    pub target_drive: String,
    pub staging_drive: String,
    pub firmware_type: String,
    pub partition_style: String,
    pub is_dry_run: bool,
    pub bypass_win11_requirements: bool,
    pub create_local_account: bool,
    pub local_username: String,
    pub local_password: String,
    pub computer_name: String,
    pub time_zone: String,
    pub backup_current_drivers: bool,
    pub apply_optimizer_on_first_logon: bool,
    pub install_softwares_on_first_logon: bool,
    pub auto_reboot_to_winpe: bool,
    pub auto_split_c_for_bfos: bool,
    pub auto_split_size_gb: i32,
    pub auto_cleanup_bfos_after_install: bool,
    pub enable_dotnet35_offline: bool,
    pub post_install_language_code: String,
    pub extra_drivers_folder: String,
    pub target_disk_number: i32,
    pub target_partition_number: i32,
    pub target_is_bitlocker_encrypted: bool,
}

impl Default for ReinstallPlan {
    fn default() -> Self {
        Self {
            source_image_path: String::new(),
            image_index: 1,
            image_name: "Windows".to_string(),
            image_architecture: "x64".to_string(),
            target_drive: "C:".to_string(),
            staging_drive: "D:".to_string(),
            firmware_type: "UEFI".to_string(),
            partition_style: "GPT".to_string(),
            is_dry_run: true,
            bypass_win11_requirements: true,
            create_local_account: true,
            local_username: "Admin".to_string(),
            local_password: String::new(),
            computer_name: "ALLTECH-PC".to_string(),
            time_zone: "SE Asia Standard Time".to_string(),
            backup_current_drivers: true,
            apply_optimizer_on_first_logon: true,
            install_softwares_on_first_logon: true,
            auto_reboot_to_winpe: true,
            auto_split_c_for_bfos: false,
            auto_split_size_gb: 14,
            auto_cleanup_bfos_after_install: true,
            enable_dotnet35_offline: true,
            post_install_language_code: String::new(),
            extra_drivers_folder: String::new(),
            target_disk_number: -1,
            target_partition_number: -1,
            target_is_bitlocker_encrypted: false,
        }
    }
}

impl ReinstallPlan {
    pub fn is_windows7(&self) -> bool {
        let s = format!("{} {}", self.image_name, self.source_image_path).to_ascii_lowercase();
        s.contains("windows 7")
            || s.contains("win 7")
            || s.contains("win7")
            || s.contains("windows_7")
    }

    pub fn is_windows8_or_81(&self) -> bool {
        let s = format!("{} {}", self.image_name, self.source_image_path).to_ascii_lowercase();
        s.contains("windows 8")
            || s.contains("win 8")
            || s.contains("win8")
            || s.contains("windows_8")
    }

    pub fn is_legacy_windows7_or_8(&self) -> bool {
        self.is_windows7() || self.is_windows8_or_81()
    }

    pub fn unattend_architecture(&self) -> &'static str {
        let a = self.image_architecture.trim().to_ascii_lowercase();
        if a == "x86" || a.contains("32") {
            return "x86";
        }
        if a.contains("arm64") {
            return "arm64";
        }
        if a == "x64" || a == "amd64" {
            return "amd64";
        }
        let s = format!("{} {}", self.image_name, self.source_image_path).to_ascii_lowercase();
        if s.contains("x86") || s.contains("x32") || s.contains("32-bit") {
            "x86"
        } else {
            "amd64"
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReinstallProgress {
    pub step_index: i32,
    pub total_steps: i32,
    pub percent: f32,
    pub status_text: String,
    pub log_line: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CustomIsoBuildRequest {
    pub source_iso_path: String,
    pub image_index: i32,
    pub image_name: String,
    pub image_architecture: String,
    pub output_iso_path: String,
    pub extra_drivers_folder: String,
    pub post_install_language_code: String,
    pub embed_unattend: bool,
    pub bypass_win11: bool,
    pub local_user: String,
    pub computer_name: String,
    pub embed_optimizer: bool,
    pub embed_softwares: bool,
}

impl Default for CustomIsoBuildRequest {
    fn default() -> Self {
        Self {
            source_iso_path: String::new(),
            image_index: 1,
            image_name: "Windows".to_string(),
            image_architecture: "x64".to_string(),
            output_iso_path: String::new(),
            extra_drivers_folder: String::new(),
            post_install_language_code: String::new(),
            embed_unattend: true,
            bypass_win11: true,
            local_user: "Admin".to_string(),
            computer_name: "ALLTECH-PC".to_string(),
            embed_optimizer: true,
            embed_softwares: true,
        }
    }
}
