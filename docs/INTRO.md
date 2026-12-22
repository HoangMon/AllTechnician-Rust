# AllTechnician `v1.0.0` — Bộ Công Cụ Kỹ Thuật Viên Windows Toàn Diện

> **Nhẹ · Nhanh · An Toàn · Độc Lập 1 File `.exe` (~12.04 MB)**  
> Viết hoàn toàn bằng **Rust Native** (`eframe / egui + Tokio + Win32 API`) — không cần cài `.NET Runtime`, không cần `WebView2`, khởi động tức thì trên PC, Máy Ảo (VM) & Windows ARM64.

---

## 1. AllTechnician là gì?

**AllTechnician** là ứng dụng hợp nhất toàn bộ các công cụ mà kỹ thuật viên máy tính, bộ phận IT Support và người dùng nâng cao cần trong quá trình **cài đặt, tối ưu, bảo trì và cứu hộ Windows**.

Thay vì phải mang theo hàng chục phần mềm rời rạc (Rufus, WinToHDD, CrystalDiskInfo, DISM++, Office Tool Plus, script sửa lỗi mạng/máy in, công cụ dọn KMS...), tất cả được đóng gói gọn trong **1 tệp thực thi duy nhất `AllTechnician.exe`** với giao diện **Modern Minimalist** tinh gọn, hỗ trợ chuyển đổi tức thì **Sáng / Tối (Dark / Light)** và **Song ngữ Tiếng Việt / English**.

---

## 2. Điểm Nổi Bật

- **Siêu nhẹ, khởi động tức thì trên cả PC, Máy Ảo (VM) & Windows ARM64:** Biên dịch mã máy gốc bằng Rust (~12.04 MB), tự nhận diện VM/ARM64 với 3 tầng fallback đồ họa (`OpenGL Glow` ↔ `WGPU DX12` → `Software`), quét phần cứng `< 5ms` ở khung hình đầu tiên.
- **Giao diện Modern Minimalist tối giản, mượt mà:**
  - Icon tia chớp đồng bộ 100% cho `.exe`, Titlebar, Taskbar và Top Bar; nền **Graphite Dark** tương phản cao & **Alabaster Light** sạch mắt.
  - Thanh Top Bar gọn nhẹ hiển thị tức thì 4 trạng thái phần cứng chỉ đọc (`UEFI/GPT · RAM`, `TPM 2.0`, `BitLocker`, `Storage`) đồng bộ kích thước `28px` với nút **`DRY-RUN / REAL MODE`**.
  - Sidebar chia rõ **3 nhóm nghiệp vụ** kèm ô tìm nhanh chức năng và **hiệu ứng chuyển trang mượt `180ms`**; Trang Chủ có bộ lọc chuyển nhóm (`Tất cả · Cài Đặt · Phần Cứng · Sửa Lỗi`) và thanh dung lượng ổ đĩa trực quan.
  - **Thanh theo dõi tiến trình tải toàn cục** ghim ngay dưới Top Bar, giúp theo dõi tốc độ và phần trăm tải liên tục dù chuyển sang bất kỳ màn hình nào.
- **An toàn tối đa, chống bấm nhầm:**
  - Mặc định bật **DRY-RUN** cho Cài Win 1-Click để xem trước toàn bộ kịch bản mà không chạm ổ đĩa.
  - Có **hộp thoại cảnh báo xác nhận (Confirmation Dialog)** khi chuyển sang **REAL MODE** và trước mọi tác vụ can thiệp sâu vào Windows, phân vùng, USB, BitLocker hay KMS.
  - Bảo vệ phân vùng hệ thống `C:` và chỉ cho phép chọn ổ USB Removable khi tạo USB Boot.
- **100% Song ngữ Việt / Anh:** Từ thanh công cụ, hộp thoại, 24 tác vụ sửa lỗi đến toàn bộ mô tả 19 bộ cài ISO và 44 phần mềm.

---

## 3. Trọn Bộ 16 Màn Hình Chức Năng

### Nhóm 1 — Cài Đặt & Triển Khai Windows
| # | Chức năng | Mô tả ngắn |
|---|---|---|
| 1 | **Tổng Quan (`Overview`)** | Xem nhanh OS, CPU, RAM, UEFI/GPT, TPM 2.0, BitLocker, Driver ổ cứng, dung lượng phân vùng & mở nhanh mọi công cụ |
| 2 | **Cài Win 1-Click (`BFOS`)** | Bung ISO/WIM/ESD trực tiếp từ ổ cứng qua WinPE không cần USB, tự sinh `autounattend.xml` (Win 7/8.1/10/11), Bypass TPM 2.0 & tạo Local Account |
| 3 | **Kho ISO & Dán Link** | 19 bản ISO Windows chính chủ & siêu nhẹ (Win 10/11 LTSC, Retail, Tiny10/11, Win 7/8.1, Server) + tải 8 luồng tốc độ cao |
| 4 | **Tối Ưu & Phần Mềm** | 19 tinh chỉnh tối ưu Windows + cài tự động hoặc tải offline 44 phần mềm thông dụng (Winget / Direct URL / Portable ZIP) |
| 5 | **Cài & Sửa Lỗi Office** | Tải & cài Microsoft Office 2019/2021/2024/365 chính chủ từ MS CDN (ODT), kèm tùy chọn Project/Visio, QuickRepair & kiểm tra bản quyền |
| 6 | **Custom ISO Builder** | Xuất phiên bản Windows, nhúng Driver INF, `autounattend.xml`, script tối ưu và đóng gói thành ISO Bootable BIOS+UEFI bằng **bộ tạo ISO thuần Rust** (không cần `oscdimg.exe`) |

### Nhóm 2 — Phần Cứng & Ổ Đĩa
| # | Chức năng | Mô tả ngắn |
|---|---|---|
| 7 | **Quét & Cài Driver** | Quét thiết bị PnP thiếu/lỗi driver, cài WHQL qua Windows Update, Backup/Restore INF & tra cứu Microsoft Update Catalog |
| 8 | **Ổ Cứng · RAM & Dọn Rác** | Đọc S.M.A.R.T ổ đĩa, giải phóng Standby RAM bằng Win32 Native, Test RAM nhanh 4-pattern & dọn rác thông minh 7 danh mục |
| 9 | **Chia Ổ & Phân Vùng** | Tách ổ `C:` an toàn (giữ sàn tối thiểu 35 GB), mở rộng gộp vùng trống, xóa phân vùng dữ liệu & tắt Hibernation |
| 10 | **Tạo USB Boot** | Tạo USB cài Windows (GPT/FAT32 tự cắt `install.wim > 4 GB` hoặc MBR/NTFS) & USB WinPE cứu hộ 2 phân vùng ẩn `0x1C` chống virus |
| 11 | **Quản Lý BitLocker** | Quét trạng thái mã hóa, **Bật mã hóa** (tự sinh Recovery Password 48 số), **Tắt/Giải mã** và xuất file Recovery Key (`.txt`) |

### Nhóm 3 — Sửa Lỗi & Bảo Trì
| # | Chức năng | Mô tả ngắn |
|---|---|---|
| 12 | **Sửa Lỗi Windows (24 tác vụ)** | 1-Click reset mạng/DNS, Firewall, Store, âm thanh, USB Token TLS 1.2, SFC/DISM, gỡ sạch 360/WPS/Opera, khóa IFEO & xóa `Windows.old` |
| 13 | **Sao Lưu & Phục Hồi** | Sao lưu/phục hồi siêu tốc 8 thư mục người dùng + Bookmarks Chrome/Edge bằng **Robocopy 8 luồng (`/MT:8`)** & tạo System Restore Point |
| 14 | **Máy In & Share LAN** | Sửa lỗi Share máy in LAN (`0x0000011b`, `0x00000709`, `0x00000bcb`), Canon LBP 2900/3000 CAPT, Local Port UNC & kho 41 hãng driver máy in |
| 15 | **Gỡ Crack & Bản Quyền** | Đọc Key OEM trong BIOS, kiểm tra trạng thái kích hoạt Windows/Office & dọn sạch dấu vết KMS / Crack / Ohook |
| 16 | **Cài Đặt & Giới Thiệu (`About`)** | Đổi Sáng/Tối, Tiếng Việt/English, bật/tắt Dry-Run, thư mục lưu ISO mặc định & xem thông tin tác giả/bản quyền |

---

## 4. Yêu Cầu Hệ Thống & Cách Sử Dụng

- **Hệ điều hành:** Windows 10 / Windows 11 (64-bit).
- **Quyền thực thi:** Chạy trực tiếp `AllTechnician.exe` (bản Release tự yêu cầu quyền Administrator để thao tác đầy đủ các tính năng hệ thống).
- **Cách build từ mã nguồn:**
  ```powershell
  # Kiểm thử tự động (19 bài test an toàn read-only / Dry-Run)
  cargo test -- --nocapture --test-threads=1

  # Biên dịch bản Release tối ưu dung lượng & tốc độ
  cargo build --release
  ```

---

## 5. Tài Liệu Liên Quan

- Đặc tả & thiết kế hệ thống (Tiếng Việt): [DOCUMENTATION_VI.md](DOCUMENTATION_VI.md)
- System Specification & Design (English): [DOCUMENTATION_EN.md](DOCUMENTATION_EN.md)
- Bộ Test Case (Tiếng Việt): [TEST_CASES_VI.md](TEST_CASES_VI.md)
- Test Cases & Verification (English): [TEST_CASES_EN.md](TEST_CASES_EN.md)

---

## 6. Bản Quyền & Liên Hệ

- **Giấy phép:** MIT License — Copyright © 2026 **Tuấn Minh** ([LICENSE](../LICENSE))
- **GitHub:** https://github.com/HoangMon
- **Hotline:** `0336259175`
- **Email:** `Pigger0512@gmail.com`
