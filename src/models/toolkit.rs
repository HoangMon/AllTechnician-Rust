#[derive(Debug, Clone)]
pub struct VolumePartitionInfo {
    pub drive_letter: String,
    pub label: String,
    pub file_system: String,
    pub total_gb: f64,
    pub free_gb: f64,
    pub disk_number: i32,
    pub partition_number: i32,
    pub is_system: bool,
    pub max_shrinkable_gb: f64,
    pub max_extendable_gb: f64,
}

impl VolumePartitionInfo {
    pub fn used_gb(&self) -> f64 {
        (self.total_gb - self.free_gb).max(0.0)
    }

    pub fn used_percent(&self) -> f32 {
        if self.total_gb > 0.0 {
            ((self.used_gb() / self.total_gb) * 100.0).clamp(0.0, 100.0) as f32
        } else {
            0.0
        }
    }

    pub fn role_badge(&self) -> &'static str {
        if self.is_system {
            "Hệ thống (Windows)"
        } else {
            "Dữ liệu"
        }
    }

    pub fn size_summary(&self) -> String {
        format!(
            "Trống {:.1} GB / {:.1} GB ({})",
            self.free_gb, self.total_gb, self.file_system
        )
    }

    pub fn shrink_hint(&self) -> String {
        if self.max_shrinkable_gb >= 5.0 && self.max_extendable_gb >= 1.0 {
            format!(
                "Cắt tách tối đa: ~{:.1} GB · Gộp trống khả dụng: +{:.1} GB",
                self.max_shrinkable_gb, self.max_extendable_gb
            )
        } else if self.max_shrinkable_gb >= 5.0 {
            format!("Cắt tách tối đa: ~{:.1} GB", self.max_shrinkable_gb)
        } else if self.max_extendable_gb >= 1.0 {
            format!("Có thể mở rộng thêm +{:.1} GB", self.max_extendable_gb)
        } else {
            "Không có vùng trống liền kề".to_string()
        }
    }
}

#[derive(Debug, Clone)]
pub struct BitLockerVolumeInfo {
    pub drive_letter: String,
    pub label: String,
    pub conversion_status: String,
    pub percentage_encrypted: String,
    pub protection_status: String,
    pub encryption_method: String,
    pub lock_status: String,
    pub is_encrypted_or_protected: bool,
}

impl BitLockerVolumeInfo {
    pub fn status_badge(&self) -> &'static str {
        if self.is_encrypted_or_protected {
            "🔒 ĐANG BẬT / MÃ HÓA"
        } else {
            "✓ ĐÃ TẮT (AN TOÀN)"
        }
    }

    pub fn detail_line(&self) -> String {
        format!(
            "Trạng thái: {} ({}) · Bảo vệ: {} · Chuẩn: {}",
            self.conversion_status,
            self.percentage_encrypted,
            self.protection_status,
            self.encryption_method
        )
    }
}

#[derive(Debug, Clone)]
pub struct UsbDiskInfo {
    pub disk_number: i32,
    pub friendly_name: String,
    pub size_gb: f64,
    pub drive_letters: String,
    pub partition_style: String,
}

impl UsbDiskInfo {
    pub fn display_title(&self) -> String {
        if self.drive_letters.trim().is_empty() {
            format!(
                "Disk {}: {} ({:.1} GB · {})",
                self.disk_number, self.friendly_name, self.size_gb, self.partition_style
            )
        } else {
            format!(
                "Disk {}: {} ({:.1} GB · Ổ {} · {})",
                self.disk_number,
                self.friendly_name,
                self.size_gb,
                self.drive_letters,
                self.partition_style
            )
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct WindowsLicenseInfo {
    pub edition_summary: String,
    pub expiry_summary: String,
    pub oem_key: String,
    pub detected_kms_traces: Vec<String>,
}

impl WindowsLicenseInfo {
    pub fn has_oem_key(&self) -> bool {
        !self.oem_key.trim().is_empty()
    }

    pub fn has_kms_traces(&self) -> bool {
        !self.detected_kms_traces.is_empty()
    }
}

#[derive(Debug, Clone, Default)]
pub struct OfficeLicenseReport {
    pub is_installed: bool,
    pub is_licensed: bool,
    pub crack_traces: Vec<String>,
    pub detail_lines: Vec<String>,
    pub headline: String,
}

impl OfficeLicenseReport {
    pub fn has_crack_traces(&self) -> bool {
        !self.crack_traces.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct InstalledPrinterInfo {
    pub name: String,
    pub driver_name: String,
    pub port_name: String,
    pub shared: bool,
    pub share_name: String,
    pub is_default: bool,
    pub is_virtual: bool,
}

impl InstalledPrinterInfo {
    pub fn default_badge(&self) -> String {
        if self.is_virtual {
            "Máy in ảo Windows".to_string()
        } else if self.is_default {
            "⭐ Mặc định".to_string()
        } else if self.shared {
            format!("🔗 Share: {}", self.share_name)
        } else {
            "Máy in thật".to_string()
        }
    }

    pub fn detail_line(&self) -> String {
        format!("Driver: {} · Cổng: {}", self.driver_name, self.port_name)
    }
}

#[derive(Debug, Clone)]
pub struct PrinterDriverEntry {
    pub brand: String,
    pub model: String,
    pub type_tag: String,
    pub notes: String,
    pub download_url: String,
    pub official_page_url: String,
}

impl PrinterDriverEntry {
    pub fn display_title(&self) -> String {
        format!("{} {}", self.brand, self.model)
    }
}

#[derive(Debug, Clone)]
pub struct MsCatalogDriverItem {
    pub update_id: String,
    pub title: String,
    pub products: String,
    pub classification: String,
    pub last_updated: String,
    pub size: String,
    pub search_page_url: String,
}

impl MsCatalogDriverItem {
    pub fn meta_line(&self) -> String {
        format!(
            "{} · Cập nhật: {} · Dung lượng: {}",
            self.products, self.last_updated, self.size
        )
    }
}

#[derive(Debug, Clone)]
pub struct SmartCleanupCategory {
    pub key: String,
    pub title: String,
    pub description: String,
    pub is_selected: bool,
    pub size_bytes: u64,
    pub file_count: usize,
}

impl SmartCleanupCategory {
    pub fn size_text(&self) -> String {
        if self.size_bytes >= 1_073_741_824 {
            format!("{:.2} GB", self.size_bytes as f64 / 1_073_741_824.0)
        } else {
            format!("{:.1} MB", self.size_bytes as f64 / 1_048_576.0)
        }
    }
}

#[derive(Debug, Clone)]
pub struct DownloadProgressInfo {
    pub bytes_received: u64,
    pub total_bytes: Option<u64>,
    pub speed_mbps: f64,
    pub percent: f32,
    pub status_text: String,
}

#[derive(Debug, Clone)]
pub struct MirrorProbeResult {
    pub is_reachable: bool,
    pub elapsed_ms: u64,
    pub total_bytes: Option<u64>,
    pub supports_multi_thread: bool,
    pub message: String,
}
