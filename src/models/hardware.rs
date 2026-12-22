use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrivePartitionInfo {
    pub drive_letter: String,
    pub volume_label: String,
    pub file_system: String,
    pub total_size_gb: f64,
    pub free_space_gb: f64,
    pub disk_number: i32,
    pub partition_style: String,
    pub is_system_drive: bool,
}

impl DrivePartitionInfo {
    pub fn display_name(&self) -> String {
        let lbl = if self.volume_label.trim().is_empty() {
            "Local Disk"
        } else {
            self.volume_label.trim()
        };
        format!(
            "{} {} ({:.1} GB trống / {:.1} GB · {})",
            self.drive_letter, lbl, self.free_space_gb, self.total_size_gb, self.file_system
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub firmware_type: String,
    pub partition_style: String,
    pub total_ram_gb: f64,
    pub tpm_info: String,
    pub has_tpm20: bool,
    pub tpm_detected: bool,
    pub secure_boot_status: String,
    pub is_secure_boot_enabled: bool,
    pub cpu_name: String,
    pub os_name: String,
    pub os_build: String,
    pub system_drive: String,
    pub staging_drive: String,
    pub is_administrator: bool,
    pub bitlocker_encrypted_count: usize,
    pub bitlocker_checked: bool,
    pub storage_driver_status: String,
    pub storage_driver_ok: bool,
    pub drives: Vec<DrivePartitionInfo>,
}

impl Default for HardwareInfo {
    fn default() -> Self {
        Self {
            firmware_type: "UEFI".to_string(),
            partition_style: "GPT".to_string(),
            total_ram_gb: 0.0,
            tpm_info: "Đang kiểm tra...".to_string(),
            has_tpm20: false,
            tpm_detected: false,
            secure_boot_status: "Chưa xác định".to_string(),
            is_secure_boot_enabled: false,
            cpu_name: "Đang quét...".to_string(),
            os_name: "Windows".to_string(),
            os_build: String::new(),
            system_drive: "C:".to_string(),
            staging_drive: "D:".to_string(),
            is_administrator: false,
            bitlocker_encrypted_count: 0,
            bitlocker_checked: false,
            storage_driver_status: "Đang quét...".to_string(),
            storage_driver_ok: true,
            drives: Vec::new(),
        }
    }
}

impl HardwareInfo {
    pub fn firmware_summary(&self) -> String {
        format!("{} ({})", self.firmware_type, self.partition_style)
    }

    pub fn header_hardware_badge(&self) -> String {
        format!(
            "{} · {} · {:.1} GB RAM",
            self.firmware_type, self.partition_style, self.total_ram_gb
        )
    }

    pub fn ram_and_tpm_summary(&self) -> String {
        format!("{:.1} GB RAM · {}", self.total_ram_gb, self.tpm_info)
    }

    pub fn os_full_display(&self) -> String {
        if self.os_build.trim().is_empty() {
            self.os_name.clone()
        } else {
            format!("{} ({})", self.os_name, self.os_build)
        }
    }

    pub fn drives_summary(&self) -> String {
        format!("Đích: {} | Đệm BFOS: {}", self.system_drive, self.staging_drive)
    }

    pub fn drives_summary_i18n(&self, is_en: bool) -> String {
        if is_en {
            format!("Target: {} | BFOS Staging: {}", self.system_drive, self.staging_drive)
        } else {
            self.drives_summary()
        }
    }

    pub fn tpm_short_badge(&self) -> String {
        self.tpm_short_badge_i18n(false)
    }

    pub fn tpm_short_badge_i18n(&self, is_en: bool) -> String {
        if self.has_tpm20 {
            "TPM 2.0 ✓".to_string()
        } else if self.tpm_detected {
            if is_en { "Legacy TPM ⚠".to_string() } else { "TPM Cũ ⚠".to_string() }
        } else if is_en {
            "TPM: None".to_string()
        } else {
            "TPM: Không".to_string()
        }
    }

    pub fn bitlocker_short_badge(&self) -> String {
        self.bitlocker_short_badge_i18n(false)
    }

    pub fn bitlocker_short_badge_i18n(&self, is_en: bool) -> String {
        if !self.bitlocker_checked {
            "BitLocker: ...".to_string()
        } else if self.bitlocker_encrypted_count == 0 {
            if is_en { "BitLocker: Off ✓".to_string() } else { "BitLocker: Tắt ✓".to_string() }
        } else if is_en {
            format!("BitLocker: On ({}) 🔒", self.bitlocker_encrypted_count)
        } else {
            format!("BitLocker: Bật ({} ổ) 🔒", self.bitlocker_encrypted_count)
        }
    }

    pub fn storage_driver_short_badge(&self) -> String {
        self.storage_driver_short_badge_i18n(false)
    }

    pub fn storage_driver_short_badge_i18n(&self, is_en: bool) -> String {
        let prefix = if is_en { "Storage" } else { "Driver ổ cứng" };
        if self.storage_driver_ok {
            format!("{}: {} ✓", prefix, self.storage_driver_status)
        } else {
            format!("{}: {} ⚠", prefix, self.storage_driver_status)
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct RamSnapshot {
    pub total_gb: f64,
    pub used_gb: f64,
    pub available_gb: f64,
    pub used_percent: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareDeviceInfo {
    pub friendly_name: String,
    pub class_name: String,
    pub group_name: String,
    pub status: String,
    pub problem_code: i32,
    pub hardware_id: String,
    pub manufacturer: String,
    pub driver_version: String,
}

impl HardwareDeviceInfo {
    pub fn is_missing_or_error(&self) -> bool {
        self.problem_code != 0 || !self.status.eq_ignore_ascii_case("OK")
    }

    pub fn status_badge(&self) -> String {
        if !self.is_missing_or_error() {
            "✓ Đã đủ Driver".to_string()
        } else {
            format!("⚠ Thiếu / Lỗi (Code {})", self.problem_code)
        }
    }

    pub fn sub_line(&self) -> String {
        if self.driver_version.trim().is_empty() {
            format!("[{}] · {} · {}", self.class_name, self.hardware_id, self.manufacturer)
        } else {
            format!(
                "[{}] · {} · {} · v{}",
                self.class_name, self.hardware_id, self.manufacturer, self.driver_version
            )
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskHealthInfo {
    pub device_id: String,
    pub friendly_name: String,
    pub media_type: String,
    pub bus_type: String,
    pub size_gb: f64,
    pub health_status: String,
    pub operational_status: String,
    pub temperature_c: Option<i32>,
    pub wear_percent: Option<i32>,
    pub read_errors_uncorrected: i64,
    pub write_errors_uncorrected: i64,
    pub power_on_hours: Option<i64>,
    pub predict_failure: bool,
}

impl DiskHealthInfo {
    pub fn is_healthy(&self) -> bool {
        !self.predict_failure
            && self.health_status.eq_ignore_ascii_case("Healthy")
            && self.read_errors_uncorrected == 0
            && self.write_errors_uncorrected == 0
            && self.wear_percent.map(|w| w < 85).unwrap_or(true)
    }

    pub fn status_badge(&self) -> String {
        if self.predict_failure {
            "❌ CẢNH BÁO SẮP HỎNG (S.M.A.R.T)".to_string()
        } else if !self.is_healthy() {
            format!("⚠ Cảnh báo ({})", self.health_status)
        } else {
            "✓ Tốt (Healthy)".to_string()
        }
    }

    pub fn header_line(&self) -> String {
        format!(
            "{} ({:.0} GB · {} · {})",
            self.friendly_name, self.size_gb, self.media_type, self.bus_type
        )
    }

    pub fn metrics_line(&self) -> String {
        let mut parts = Vec::new();
        if let Some(t) = self.temperature_c {
            if t > 0 && t < 120 {
                parts.push(format!("🌡 {}°C", t));
            }
        }
        if let Some(w) = self.wear_percent {
            if (0..=100).contains(&w) {
                parts.push(format!("🔋 Tuổi thọ còn {}% (hao mòn {}%)", 100 - w, w));
            }
        }
        if let Some(h) = self.power_on_hours {
            if h > 0 {
                parts.push(format!("⏱ {} giờ", h));
            }
        }
        parts.push(format!(
            "Lỗi đọc/ghi: {}/{}",
            self.read_errors_uncorrected, self.write_errors_uncorrected
        ));
        parts.join("  ·  ")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RamModuleInfo {
    pub device_locator: String,
    pub manufacturer: String,
    pub part_number: String,
    pub capacity_gb: f64,
    pub speed_mhz: i32,
    pub memory_type: String,
}

impl RamModuleInfo {
    pub fn summary_line(&self) -> String {
        let part = if self.part_number.trim().is_empty() {
            String::new()
        } else {
            format!(" ({})", self.part_number.trim())
        };
        format!(
            "{}: {:.0} GB {} · {} MHz · {}{}",
            self.device_locator,
            self.capacity_gb,
            self.memory_type,
            self.speed_mhz,
            self.manufacturer,
            part
        )
    }
}
