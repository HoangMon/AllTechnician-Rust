# AllTechnician `v1.0.0`

> **Bộ Công Cụ Kỹ Thuật Viên Windows Toàn Diện — Viết lại hoàn toàn bằng Rust Native**  
> **Siêu nhẹ (~12 MB · 1 file `.exe` độc lập) · Khởi động tức thì trên PC, Máy Ảo (VM) & Windows ARM64**

---

## Điểm Nổi Bật Ở Phiên Bản `v1.0.0`

- **Viết lại 100% bằng Rust Native:** Không cần `.NET 8.0 Runtime`, không cần `WebView2`, biên dịch ra 1 tệp thực thi duy nhất `AllTechnician.exe` (~12.04 MB).
- **Giao diện Modern Minimalist (Sáng / Tối) & Hiệu ứng mượt mà:**
  - Bảng màu **Graphite Dark** tương phản cao dịu mắt & **Alabaster Light** tối giản, đồng bộ icon tia chớp cho `.exe`, Titlebar, Taskbar và Top Bar.
  - Top Bar hiển thị 4 trạng thái phần cứng đồng bộ (`UEFI · GPT · RAM`, `TPM`, `BitLocker`, `Storage`) + nút chuyển chế độ **`DRY-RUN` / `REAL MODE`**, **`Sáng / Tối`**, **`VI / EN`** và **`Cài Đặt`**.
  - Sidebar chia rõ **3 nhóm nghiệp vụ** có ô tìm nhanh chức năng, vạch chỉ báo `3px` và **hiệu ứng chuyển trang mượt `180ms`**.
  - **Thanh theo dõi tiến trình tải toàn cục** ghim ngay dưới Top Bar, giúp theo dõi tốc độ và phần trăm tải liên tục ở mọi màn hình.
- **Tối ưu khởi động siêu nhanh cho Máy Ảo (VM) & Windows ARM64:**
  - Tự nhận diện VMware / VirtualBox / Hyper-V / QEMU / Parallels / ARM64 để dùng **3 tầng fallback đồ họa** (`OpenGL Glow` ↔ `WGPU DX12` → `Software Rendering`), tránh treo Vulkan ICD.
  - Quét phần cứng tức thì `< 5ms` bằng Win32 API ở khung hình đầu tiên, bỏ nạp font emoji 11 MB và đẩy quét dung lượng 8 thư mục sao lưu sang luồng nền.
- **100% Song ngữ Tiếng Việt / English:** Toàn bộ 16 màn hình, hộp thoại, 24 tác vụ sửa lỗi, 19 bộ cài ISO và 44 phần mềm.
- **An toàn tối đa, chống bấm nhầm:** Popup cảnh báo xác nhận khi chuyển sang **REAL MODE** và trước mọi tác vụ can thiệp sâu vào Windows, ổ đĩa, USB, BitLocker và KMS.
- **Đóng gói Custom ISO thuần Rust (`iso_writer.rs`):** Hỗ trợ ISO 9660 Level 3 (>4 GB) + Joliet + El Torito Dual-Boot BIOS/UEFI không cần `oscdimg.exe`.
- **Quản Lý BitLocker 2 chiều:** Bổ sung chức năng **Bật lại BitLocker** (tự sinh Recovery Password 48 số) bên cạnh Tắt/Giải mã và Xuất Recovery Key.

---

## Trọn Bộ 16 Màn Hình Chức Năng

### Nhóm 1 — Cài Đặt & Triển Khai (`Deployment`)
1. **Tổng Quan (`Overview`)** — Trung tâm điều khiển với 4 thẻ KPI, thanh chuyển nhóm 14 công cụ và thanh dung lượng ổ đĩa trực quan.
2. **Cài Win 1-Click (`Reinstall`)** — Cài lại Windows trực tiếp từ ổ cứng chuẩn WinToHDD (BFOS), đọc phiên bản ISO/WIM/ESD, tự sinh `autounattend.xml` (Win 7/8.1/10/11), Bypass TPM 2.0, hỗ trợ **Dry-Run** an toàn & **Real Mode**.
3. **Kho ISO & Dán Link (`IsoCatalog`)** — 19 bộ cài Windows chính chủ & siêu nhẹ (Win 10/11 LTSC, Retail, Tiny10/11, Win 7/8.1, Server), tải 8 luồng HTTP Range kiểu IDM, cô lập tiến trình theo từng ISO.
4. **Tối Ưu & Phần Mềm (`OptimizerSoftware`)** — 19 tinh chỉnh Windows Optimizer & kho cài tự động / tải offline 44 phần mềm (Winget / Direct URL / Portable ZIP).
5. **Cài & Sửa Lỗi Office (`OfficeToolkit`)** — Cài Office 2019/2021/2024/365 chính chủ Microsoft CDN (ODT), tùy chọn Project/Visio, QuickRepair, sửa icon & kiểm tra bản quyền.
6. **Custom ISO Builder (`CustomIso`)** — Đóng gói Custom ISO 7 bước (DISM Export/Mount/Add-Driver/Unattend/Scripts + bộ tạo ISO thuần Rust).

### Nhóm 2 — Phần Cứng & Ổ Đĩa (`Hardware & Disk`)
7. **Quét & Cài Driver (`DriverManager`)** — Quét thiết bị PnP thiếu/lỗi driver, cài WHQL qua Windows Update, Backup/Restore INF & tra cứu Microsoft Update Catalog.
8. **Ổ Cứng · RAM & Dọn Rác (`HardwareHealth`)** — Quét S.M.A.R.T, CHKDSK `/scan`, giải phóng Standby RAM Win32 Native, xem thanh RAM, Test RAM 4-pattern & dọn rác 7 danh mục.
9. **Chia Ổ & Phân Vùng (`PartitionManager`)** — Tách phân vùng (giữ sàn an toàn 35 GB ổ `C:`), gộp vùng trống, xóa phân vùng dữ liệu & tắt Hibernation.
10. **Tạo USB Boot (`UsbBoot`)** — USB cài Windows (GPT/FAT32 tự cắt `install.wim > 4 GB` hoặc MBR/NTFS) & USB WinPE cứu hộ 2 phân vùng ẩn `0x1C` chống virus.
11. **Quản Lý BitLocker (`BitLocker`)** — Quét trạng thái, **Bật mã hóa BitLocker**, **Tắt/Giải mã** & xuất Recovery Key (`.txt`).

### Nhóm 3 — Sửa Lỗi & Bảo Trì (`Repair & Support`)
12. **Sửa Lỗi Windows (`WindowsRepair`)** — 24 tác vụ sửa chữa 1-Click song ngữ VI/EN (mạng, Firewall, Store, âm thanh, USB Token TLS 1.2, SFC/DISM, gỡ sạch 360/WPS/Opera, khóa IFEO, xóa `Windows.old`...).
13. **Sao Lưu & Phục Hồi (`BackupRestore`)** — Sao lưu/phục hồi 8 thư mục người dùng + Bookmarks Chrome/Edge bằng `robocopy /MT:8` & tạo System Restore Point.
14. **Máy In & Share LAN (`PrinterToolkit`)** — Fix 6 bước `0x0000011b` / `0x00000709` / `0x00000040` / `0x00000bcb`, sửa Canon LBP 2900/3000 CAPT, Local Port UNC & kho 41 hãng driver máy in.
15. **Gỡ Crack & Bản Quyền (`LicenseClean`)** — Đọc Key OEM trong BIOS, kích hoạt OEM & gỡ sạch KMS / Crack / Ohook.
16. **Cài Đặt & Giới Thiệu (`Settings`)** — Đổi Sáng/Tối, Tiếng Việt/English, bật/tắt Dry-Run, thư mục tải ISO mặc định & mục **About** hiển thị thông tin tác giả.

---

## Yêu Cầu & Cách Build

- **Hệ điều hành:** Windows 10 / 11 (x64 · tương thích cả Máy Ảo & Windows ARM64)
- **Công cụ:** [Rust Toolchain (`x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
# Chạy 19 bài kiểm thử tự động an toàn (read-only / Dry-Run)
cargo test -- --nocapture --test-threads=1

# Biên dịch bản Release tối ưu dung lượng & tốc độ
cargo build --release
```

File thực thi sau khi build nằm tại: `target\release\AllTechnician.exe`

---

## Tài Liệu & Kiểm Thử

- Giới thiệu tổng quan: [docs/INTRO.md](docs/INTRO.md)
- Tài liệu đặc tả hệ thống (VI / EN): [docs/DOCUMENTATION_VI.md](docs/DOCUMENTATION_VI.md) · [docs/DOCUMENTATION_EN.md](docs/DOCUMENTATION_EN.md)
- Bộ Test Case & Báo cáo kiểm thử (VI / EN): [docs/TEST_CASES_VI.md](docs/TEST_CASES_VI.md) · [docs/TEST_CASES_EN.md](docs/TEST_CASES_EN.md)
- Cấu trúc mã nguồn: [CAU_TRUC_CODE.md](CAU_TRUC_CODE.md)

---

## Bản Quyền & Liên Hệ (License & Contact)

- **Bản quyền:** MIT License — Copyright © 2026 **Tuấn Minh** (xem [LICENSE](LICENSE))
- **GitHub:** https://github.com/HoangMon
- **Hotline:** `0336259175`
- **Email:** `Pigger0512@gmail.com`
