# Cấu Trúc Mã Nguồn `AllTechnician-Rust`

Dự án được tổ chức theo kiến trúc **4 tầng độc lập** (`config` → `models` → `services` → `ui`) giúp việc thêm tính năng mới, sửa giao diện hoặc nâng cấp logic hệ thống cực kỳ nhanh chóng và không ảnh hưởng chéo.

---

## 1. Sơ Đồ Thư Mục

```text
AllTechnician-Rust/
├── Cargo.toml                  # Cấu hình thư viện & profile Release (LTO, strip, opt-level 3)
├── build.rs                    # Tự động nhúng icon (app.ico) & manifest UAC Admin vào file .exe
├── assets/
│   ├── app.ico                 # Icon file thực thi Windows
│   ├── app_avatar.png          # Icon cửa sổ ứng dụng
│   └── app.manifest            # Quyền requireAdministrator + PerMonitorV2 DPI
├── data/
│   ├── branding.json           # Cấu hình thương hiệu (nhúng sẵn + cho phép ghi đè ngoài)
│   ├── iso_catalog.json        # Danh sách bộ cài ISO mặc định
│   └── software_catalog.json   # Danh sách phần mềm cài tự động mặc định
└── src/
    ├── main.rs                 # Điểm vào: nạp font Segoe UI tiếng Việt, mở cửa sổ 1280x780
    ├── app.rs                  # Khung ứng dụng, Sidebar 15 mục, Top Bar, kênh sự kiện Tokio->UI
    ├── config/
    │   └── catalog.rs          # Đọc/ghi JSON cấu hình (ưu tiên file ngoài cạnh .exe, fallback nhúng)
    ├── models/
    │   ├── branding.rs         # BrandingConfig
    │   ├── catalog.rs          # IsoCatalogItem, IsoMirror, SoftwareItem, OptimizerOptions
    │   ├── hardware.rs         # HardwareInfo, DrivePartitionInfo, DiskHealthInfo, RamModuleInfo...
    │   ├── reinstall.rs        # ReinstallPlan, ReinstallProgress, WimImageEdition, CustomIsoBuildRequest
    │   └── toolkit.rs          # VolumePartitionInfo, BitLockerVolumeInfo, UsbDiskInfo, License, Printer...
    ├── services/
    │   ├── win32_native.rs     # Gọi Win32 API trực tiếp (RAM, Standby Purge, Firmware, IOCTL, Registry)
    │   ├── process_runner.rs   # Chạy tiến trình hệ thống & PowerShell Base64 UTF-16LE, lọc lỗi CLIXML
    │   ├── hardware_scanner.rs # Quét phần cứng nhanh kết hợp Win32 + TPM/PartitionStyle
    │   ├── downloader.rs       # Tải 8 luồng HTTP Range + giải mã fido://, archive-item://, Google Drive
    │   ├── iso_inspector.rs    # Đọc header nhị phân WIM/ESD 208-byte & kiểm tra SHA-1
    │   ├── unattend.rs         # Sinh autounattend.xml cho 3 nhánh Win 7 / Win 8.1 / Win 10-11
    │   ├── optimizer.rs        # Sinh script 19 tinh chỉnh Windows Optimizer
    │   ├── software_installer.rs # Quét phần mềm đã cài + sinh script cài tự động / tải offline
    │   ├── reinstall_engine.rs # Engine cài lại Windows 1-Click chuẩn BFOS / WinPE / BCDedit
    │   ├── windows_repair.rs   # 24 tác vụ sửa lỗi hệ thống & gỡ bloatware
    │   ├── partition_manager.rs# Chia ổ, gộp ổ, xóa phân vùng an toàn & tắt Hibernation
    │   ├── bitlocker.rs        # Quét, giải mã BitLocker & xuất Recovery Key
    │   ├── printer_toolkit.rs  # Sửa 6 bước máy in LAN, Canon CAPT, Local Port & 41 hãng máy in
    │   ├── usb_boot.rs         # Tạo USB Boot 1 phân vùng & USB WinPE 2 phân vùng ẩn 0x1C
    │   ├── license_cleaner.rs  # Đọc Key OEM Mainboard & gỡ sạch KMS / HWID / TSforge / Ohook
    │   ├── office_backup.rs    # Cài/sửa Office ODT + sao lưu/phục hồi 8 thư mục + Restore Point
    │   ├── driver_manager.rs   # Quét thiếu Driver, cài WHQL Windows Update, DISM/PnPUtil & MS Catalog
    │   ├── health_service.rs   # S.M.A.R.T, CHKDSK, Test RAM 4-pattern, Dọn rác 7 mục & vào UEFI
    │   └── custom_iso_builder.rs # Đóng gói Custom Bootable ISO 7 bước
    └── ui/
        ├── theme.rs            # Toàn bộ bảng màu (Sáng/Tối, Sidebar, Badge, Console)
        ├── components.rs       # Các widget dùng chung (Card, Button, Badge, Console log)
        ├── dialogs.rs          # Các hộp thoại Modal (Thông báo, Xem Script, TPM Win11, LAN Cred...)
        └── views/              # 15 màn hình chức năng tách riêng từng file (.rs)
```

---

## 2. Hướng Dẫn Chỉnh Sửa Nhanh Theo Nhu Cầu

| Muốn chỉnh sửa điều gì? | Mở trực tiếp file này |
|---|---|
| Đổi màu sắc, giao diện sáng/tối, nút bấm | `src/ui/theme.rs` và `src/ui/components.rs` |
| Thêm / sửa link ISO Windows mặc định | `data/iso_catalog.json` |
| Thêm / sửa phần mềm cài tự động | `data/software_catalog.json` |
| Đổi tên thương hiệu / tiêu đề mặc định | `data/branding.json` |
| Sửa giao diện của 1 màn hình cụ thể | `src/ui/views/<ten_man_hinh>.rs` |
| Thêm 1 tác vụ sửa lỗi Windows mới | `src/services/windows_repair.rs` (thêm vào mảng `REPAIR_TASKS` và nhánh `match`) |
| Thêm hãng / dòng máy in mới | `src/services/printer_toolkit.rs` (`get_printer_driver_database`) |
| Chỉnh sửa nội dung `autounattend.xml` | `src/services/unattend.rs` |
| Chỉnh sửa 19 tinh chỉnh Windows Optimizer | `src/services/optimizer.rs` |
| Chỉnh sửa luồng WinPE / BFOS | `src/services/reinstall_engine.rs` |
