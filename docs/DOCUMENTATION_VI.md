# TÀI LIỆU ĐẶC TẢ VÀ THIẾT KẾ HỆ THỐNG — ALLTECHNICIAN

> **Ứng dụng Bộ Công Cụ Kỹ Thuật Viên Windows Toàn Diện (All-in-One Windows Technician Toolkit)**  
> **Nền tảng triển khai:** Rust Native Desktop (`eframe / egui + Tokio + Win32 API`)  
> **Tác giả & Bản quyền:** **Tuấn Minh** (MIT License) · **GitHub:** https://github.com/HoangMon/AllTechnician-Rust · **Hotline:** `0336259175` · **Email:** `Pigger0512@gmail.com`  
> **Phiên bản ứng dụng & tài liệu:** `v1.0.0` · **Cập nhật:** 22/12/2026

---

## MỤC LỤC

- [CHƯƠNG 1. GIỚI THIỆU](#chương-1-giới-thiệu)
  - [1.1. Lý do chọn app](#11-lý-do-chọn-app)
  - [1.2. Mục tiêu của app](#12-mục-tiêu-của-app)
  - [1.3. Phạm vi của app](#13-phạm-vi-của-app)
  - [1.4. Phương pháp nghiên cứu và tiếp cận](#14-phương-pháp-nghiên-cứu-và-tiếp-cận)
  - [1.5. Công cụ và công nghệ sử dụng](#15-công-cụ-và-công-nghệ-sử-dụng)
- [CHƯƠNG 2. CƠ SỞ LÝ THUYẾT](#chương-2-cơ-sở-lý-thuyết)
  - [2.1. Khung lý thuyết nền tảng](#21-khung-lý-thuyết-nền-tảng)
  - [2.2. Khung lý thuyết liên quan đến đề tài](#22-khung-lý-thuyết-liên-quan-đến-đề-tài)
  - [2.3. Phân tích dữ liệu đầu vào (Input)](#23-phân-tích-dữ-liệu-đầu-vào-input)
  - [2.4. Phân tích quá trình xử lý (Processing)](#24-phân-tích-quá-trình-xử-lý-processing)
  - [2.5. Phân tích dữ liệu đầu ra (Output)](#25-phân-tích-dữ-liệu-đầu-ra-output)
- [CHƯƠNG 3. PHÂN TÍCH YÊU CẦU HỆ THỐNG](#chương-3-phân-tích-yêu-cầu-hệ-thống)
  - [3.1. Mô tả bài toán](#31-mô-tả-bài-toán)
  - [3.2. Xác định các bên liên quan (Stakeholders)](#32-xác-định-các-bên-liên-quan-stakeholders)
  - [3.3. Context Diagram (Sơ đồ ngữ cảnh)](#33-context-diagram-sơ-đồ-ngữ-cảnh)
  - [3.4. Đặc tả yêu cầu hệ thống (SRS)](#34-đặc-tả-yêu-cầu-hệ-thống-srs)
  - [3.5. Phạm vi và ràng buộc](#35-phạm-vi-và-ràng-buộc)
- [CHƯƠNG 4. ĐẶC TẢ VÀ THIẾT KẾ HỆ THỐNG](#chương-4-đặc-tả-và-thiết-kế-hệ-thống)
  - [4.1. Biểu đồ Use Case](#41-biểu-đồ-use-case)
  - [4.2. Biểu đồ hoạt động (Activity Diagram)](#42-biểu-đồ-hoạt-động-activity-diagram)
  - [4.3. Biểu đồ tuần tự (Sequence Diagram)](#43-biểu-đồ-tuần-tự-sequence-diagram)
  - [4.4. Biểu đồ trạng thái (State Diagram)](#44-biểu-đồ-trạng-thái-state-diagram)
  - [4.5. Biểu đồ lớp (Class Diagram)](#45-biểu-đồ-lớp-class-diagram)
  - [4.6. Mô hình cơ sở dữ liệu và từ điển dữ liệu](#46-mô-hình-cơ-sở-dữ-liệu-và-từ-điển-dữ-liệu)
- [CHƯƠNG 5. THIẾT KẾ GIAO DIỆN, KIỂM THỬ VÀ ĐÁNH GIÁ](#chương-5-thiết-kế-giao-diện-kiểm-thử-và-đánh-giá)
  - [5.1. Kiến trúc tổng thể của UI Prototype](#51-kiến-trúc-tổng-thể-của-ui-prototype)
  - [5.2. Thiết kế các chức năng chính](#52-thiết-kế-các-chức-năng-chính)
  - [5.3. Thiết kế mô hình dữ liệu và cơ chế lưu trữ mô phỏng](#53-thiết-kế-mô-hình-dữ-liệu-và-cơ-chế-lưu-trữ-mô-phỏng)
  - [5.4. Thiết kế cơ chế thông báo và nhật ký](#54-thiết-kế-cơ-chế-thông-báo-và-nhật-ký)
  - [5.5. Nguyên tắc thiết kế giao diện và tổ chức màn hình](#55-nguyên-tắc-thiết-kế-giao-diện-và-tổ-chức-màn-hình)
  - [5.10. Kiểm thử và đánh giá UI Prototype](#510-kiểm-thử-và-đánh-giá-ui-prototype)
- [CHƯƠNG 6. KẾT LUẬN VÀ HƯỚNG PHÁT TRIỂN](#chương-6-kết-luận-và-hướng-phát-triển)
  - [6.1. Kết quả đạt được](#61-kết-quả-đạt-được)
  - [6.2. Hạn chế](#62-hạn-chế)
  - [6.3. Hướng phát triển](#63-hướng-phát-triển)

---

# CHƯƠNG 1. GIỚI THIỆU

## 1.1. Lý do chọn app

Trong thực tế vận hành, bảo trì và sửa chữa máy tính Windows tại cửa hàng dịch vụ, phòng IT doanh nghiệp cũng như hỗ trợ kỹ thuật cá nhân, kỹ thuật viên thường phải thao tác lặp đi lặp lại rất nhiều công đoạn rời rạc: kiểm tra cấu hình phần cứng (UEFI/GPT, TPM 2.0, BitLocker, Intel RST/VMD), tải bộ cài ISO Windows, tạo USB Boot hoặc cài Windows không cần USB, sao lưu dữ liệu khách hàng, cài đặt hàng loạt phần mềm văn phòng (Office, trình duyệt, bộ gõ, công cụ nén), cài driver, sửa lỗi mạng/máy in/Windows Update và dọn rác hệ thống.

Các công cụ hiện có thường tồn tại các bất cập sau:
1. **Phân mảnh công cụ:** Phải cài và mang theo hàng chục phần mềm nhỏ lẻ (Rufus, WinToHDD, CrystalDiskInfo, DISM++, Office Tool Plus, công cụ dọn KMS, script dòng lệnh...), tốn thời gian tìm kiếm và dễ sai sót.
2. **Phụ thuộc runtime nặng nề:** Nhiều ứng dụng kỹ thuật viết bằng .NET/Electron yêu cầu cài sẵn .NET Runtime, WebView2 hoặc chiếm hàng trăm MB RAM, khó chạy ổn định trên máy tính cấu hình yếu hoặc môi trường cứu hộ.
3. **Thiếu tính an toàn và minh bạch:** Nhiều script tự động không có chế độ mô phỏng thử nghiệm (*Dry-Run*), không ghi nhật ký thời gian thực, dễ gây mất dữ liệu nếu kỹ thuật viên bấm nhầm.

Từ thực tiễn đó, ứng dụng **AllTechnician** được xây dựng lại hoàn toàn bằng ngôn ngữ **Rust** thành một tệp thực thi độc lập duy nhất (`AllTechnician.exe`, dung lượng ~12 MB, không cần cài runtime phụ), tích hợp trọn bộ **16 màn hình chức năng** dành riêng cho kỹ thuật viên Windows.

## 1.2. Mục tiêu của app

- **Hợp nhất quy trình kỹ thuật:** Tập trung toàn bộ 15 nhóm nghiệp vụ kỹ thuật Windows + 1 trang Cài Đặt vào một giao diện thống nhất, trực quan.
- **Hiệu suất cao & siêu nhẹ:** Biên dịch mã máy gốc bằng Rust, khởi động tức thì, tiêu thụ RAM thấp, tương thích đa dạng cấu hình từ máy yếu (RAM 4 GB) đến máy trạm hiện đại.
- **An toàn tối đa cho dữ liệu:** Tích hợp chế độ **Dry-Run** mặc định cho Cài Win 1-Click, kiểm tra quyền **Administrator** trước khi chạy tác vụ hệ thống, bảo vệ phân vùng hệ thống `C:`, và chỉ liệt kê ổ USB Removable khi tạo USB Boot.
- **Trải nghiệm hiện đại & thân thiện:** Hỗ trợ chuyển đổi tức thì **Sáng / Tối (Dark / Light Mode)**, **song ngữ Tiếng Việt / English**, thanh trạng thái phần cứng thời gian thực (`UEFI·GPT·RAM`, `TPM`, `BitLocker`, `Driver ổ cứng`) và thanh theo dõi tiến trình tải toàn cục.
- **Kiến trúc sạch, dễ bảo trì:** Phân tách rõ 4 tầng (`config`, `models`, `services`, `ui`) và lưu dữ liệu danh mục bằng JSON có thể chỉnh sửa ngoài không cần biên dịch lại.

## 1.3. Phạm vi của app

Ứng dụng hoạt động trên hệ điều hành **Microsoft Windows (Windows 10 / Windows 11, kiến trúc x64)** và bao phủ 2 nhóm nghiệp vụ chính:

- **Nhóm 1 — Cài Đặt & Triển Khai Windows:**
  1. Tổng Quan & Cấu Hình hệ thống (`Home`).
  2. Cài Win 1-Click không cần USB chuẩn BFOS/WinPE (`Reinstall`).
  3. Kho Tải ISO Windows 19 phiên bản & Dán link tải trực tiếp 8 luồng (`IsoCatalog`).
  4. Tối Ưu hóa 19 tinh chỉnh Windows & Cài đặt 44 Phần Mềm tự động (`OptimizerSoftware`).
  5. Cài đặt Office chính chủ MS CDN (ODT) & Sửa lỗi Office (`OfficeToolkit`).
  6. Đóng gói bộ cài Windows tùy chỉnh (`CustomIso`).
- **Nhóm 2 — Công Cụ Kỹ Thuật (Toolkit):**
  7. Quét & Cài Driver, Backup/Restore INF, tra cứu Microsoft Update Catalog (`DriverManager`).
  8. Kiểm tra sức khỏe Ổ cứng SMART, RAM, Test RAM nhanh & Dọn rác thông minh 7 nhóm (`HardwareHealth`).
  9. Sửa Lỗi Windows 1-Click với 24 tác vụ kỹ thuật (`WindowsRepair`).
  10. Sao Lưu & Phục Hồi 8 thư mục người dùng bằng Robocopy 8 luồng & System Restore Point (`BackupRestore`).
  11. Quản lý Chia Ổ & Phân Vùng (`PartitionManager`).
  12. Quản lý Máy In, CSDL 41 Driver hãng & Sửa lỗi Share LAN (`PrinterToolkit`).
  13. Tạo USB Boot Windows & Dual WinPE (`UsbBoot`).
  14. Kiểm tra Bản Quyền Windows/Office, Gỡ dấu vết Crack/KMS & Kích hoạt OEM (`LicenseClean`).
  15. Kiểm tra & Tắt/Giải mã BitLocker (`BitLocker`).
  16. Trang Cài Đặt giao diện, ngôn ngữ, chế độ an toàn và thư mục mặc định (`Settings`).

## 1.4. Phương pháp nghiên cứu và tiếp cận

- **Phân tích nghiệp vụ thực tế (Domain Analysis):** Khảo sát quy trình chuẩn của kỹ thuật viên cài máy, cứu hộ và xử lý sự cố Windows; phân rã thành các dịch vụ độc lập (18 service).
- **Kỹ thuật dịch ngược & chuẩn hóa kiến trúc:** Phân tích nghiệp vụ từ phiên bản nguyên mẫu .NET/WPF, tái thiết kế theo mô hình hướng sự kiện bất đồng bộ (*Async Event-Driven Architecture*) trong Rust để giao diện không bao giờ bị đơ khi chạy lệnh hệ thống nặng.
- **Phát triển lặp và kiểm thử tự động (Iterative Development & Automated Testing):** Xây dựng bộ 17 bài kiểm thử tự động (`cargo test`) ở chế độ chỉ đọc/Dry-Run và bộ 60 Test Case (`TEST_CASES.md`) để xác minh liên tục độ chính xác và an toàn.

## 1.5. Công cụ và công nghệ sử dụng

| Hạng mục | Công nghệ / Thư viện | Vai trò trong hệ thống |
|---|---|---|
| Ngôn ngữ lập trình | **Rust (Edition 2021)** | An toàn bộ nhớ không cần Garbage Collector, hiệu năng native cao, đóng gói 1 file `.exe` |
| Giao diện đồ họa (GUI) | **eframe 0.31 / egui 0.31** (`wgpu` DX12/DX11/WARP) | Immediate-Mode GUI 60 FPS, hỗ trợ DPI scaling, font tiếng Việt Segoe UI & Consolas |
| Bất đồng bộ (Async Runtime) | **Tokio 1.x** (`rt-multi-thread`) | Chạy nền toàn bộ tác vụ quét phần cứng, tải ISO 8 luồng, thực thi tiến trình hệ thống |
| Mạng & Tải xuống | **reqwest 0.12** (`rustls-tls`), `futures-util` | Tải HTTP/HTTPS đa luồng (Range requests), kiểm tra mirror, tra cứu MS Catalog |
| Tương tác hệ điều hành | **windows-sys 0.59**, PowerShell, DISM, BCDEdit, Robocopy, `manage-bde`, `slmgr` | Đọc RAM Win32 Native, nâng quyền UAC, thực thi công cụ hệ thống Windows chuẩn |
| Dữ liệu & Cấu hình | **serde / serde_json**, `include_str!` | Lưu/đọc cấu hình JSON ngoài (`Config/`, `Data/`) và nhúng dữ liệu mặc định trong binary |
| Tiện ích Desktop | **rfd 0.15** (File Dialog), **arboard 3.7** (Clipboard), **winres 0.1** (Icon & UAC Manifest) | Chọn file/thư mục gốc Windows, sao chép nhật ký, nhúng icon và manifest `requireAdministrator` |

---

# CHƯƠNG 2. CƠ SỞ LÝ THUYẾT

## 2.1. Khung lý thuyết nền tảng

1. **Kiến trúc Immediate-Mode GUI (IMGUI — `egui`):**
   - Khác với Retained-Mode GUI (WPF/WinForms) phải duy trì cây đối tượng UI phức tạp và cơ chế data-binding hai chiều dễ rò rỉ bộ nhớ, IMGUI vẽ lại giao diện trực tiếp từ trạng thái ứng dụng (`AllTechnicianApp`) ở mỗi khung hình.
   - Mọi thay đổi về **Theme (Sáng/Tối)**, **Ngôn ngữ (VI/EN)** hoặc **Tiến trình tải** được phản ánh tức thì trên toàn bộ 16 màn hình mà không cần phát sự kiện đồng bộ thủ công.
2. **Mô hình Bất đồng bộ và Truyền thông điệp (Async Actor / Channel Pattern):**
   - Luồng UI chính (`eframe::App::update`) tuyệt đối không thực hiện I/O chặn (*blocking I/O*).
   - Các tác vụ hệ thống được khởi chạy trên `tokio::runtime::Runtime` và gửi kết quả/nhật ký về luồng UI qua kênh không khóa `tokio::sync::mpsc::UnboundedChannel<AppEvent>`, kết hợp `ctx.request_repaint()` để cập nhật mượt mà theo thời gian thực.
3. **An toàn bộ nhớ & Quản lý tài nguyên trong Rust (Ownership & Borrowing):**
   - Cơ chế kiểm tra quyền sở hữu tại thời điểm biên dịch loại bỏ lỗi con trỏ null, race condition và tràn bộ nhớ khi xử lý luồng tải đa tuyến và bộ đệm kiểm tra RAM.

## 2.2. Khung lý thuyết liên quan đến đề tài

- **Chuẩn khởi động UEFI/GPT & BIOS/MBR:** Cơ chế nhận diện phân vùng EFI System Partition (ESP), bảng phân vùng GPT/MBR, bộ nạp khởi động `bcdboot.exe` / `bcdedit.exe` (`/bootsequence` chạy WinPE 1 lần duy nhất).
- **Triển khai Windows không giám sát (Unattended Windows Setup):** Chuẩn tệp cấu hình `autounattend.xml` qua các pha `windowsPE`, `specialize`, `oobeSystem`, cùng cơ chế `SetupComplete.cmd` và Scheduled Task sau đăng nhập đầu tiên (*FirstLogon*).
- **Quản lý ảnh đĩa Windows (DISM / WIM / ESD):** Đọc danh sách phiên bản (`/Get-WimInfo`), áp dụng ảnh (`/Apply-Image`), nhúng driver (`/Add-Driver`) và đóng gói ISO (`oscdimg.exe`).
- **Tải tệp đa luồng HTTP Range (Segmented Downloading):** Chia tệp lớn thành tối đa 8 phân đoạn tải song song bằng HTTP Header `Range: bytes=start-end`, theo dõi tốc độ, dung lượng và hỗ trợ hủy tức thì qua cờ nguyên tử `Arc<AtomicBool>`.
- **Kiểm tra & bảo trì hệ thống Windows:** SMART disk health, Win32 `GlobalMemoryStatusEx`, Robocopy đa luồng (`/MT:8`), PnPUtil, `manage-bde` (BitLocker), `slmgr.vbs` / OSPP (bản quyền).

## 2.3. Phân tích dữ liệu đầu vào (Input)

| Nhóm đầu vào | Nguồn dữ liệu | Định dạng / Kiểu dữ liệu | Mục đích sử dụng |
|---|---|---|---|
| Cấu hình & Danh mục | `branding.json`, `iso_catalog.json`, `software_catalog.json`, `optimizer_prefs.json`, `ui_prefs.json` | JSON (nhúng sẵn + file ngoài) | Cung cấp danh mục 19 ISO, 44 phần mềm, 19 tùy chọn tối ưu, chế độ Sáng/Tối, VI/EN |
| Tham số người dùng | Thao tác trên 16 màn hình UI | `String`, `bool`, `usize`, `PathBuf` | Chọn file ISO/WIM/ESD, thư mục đích, mật khẩu/tài khoản Local, dung lượng tách ổ, từ khóa lọc |
| Thông tin hệ thống | Win32 API, WMI/PowerShell, DISM, `manage-bde`, `slmgr` | Struct Rust (`HardwareInfo`, `VolumePartitionInfo`, `BitLockerVolumeInfo`...) | Nhận diện cấu hình thực tế của máy đang chạy |
| Tệp bộ cài & liên kết mạng | File `.iso`/`.wim`/`.esd`, URL HTTP/HTTPS, Google Drive, `fido://` | Binary file / URL string | Nguồn cài đặt Windows, Custom ISO, tạo USB Boot |

## 2.4. Phân tích quá trình xử lý (Processing)

Quá trình xử lý được chia thành 5 nhóm luồng chính:
1. **Luồng quét & chẩn đoán (Read-Only Diagnostics):** Quét phần cứng tổng thể khi khởi động; quét thiết bị PnP, SMART ổ cứng, RAM, phân vùng, BitLocker, máy in, USB, bản quyền theo yêu cầu.
2. **Luồng sinh mã kịch bản (Code / XML Generation):** Sinh động `autounattend.xml` theo đúng nhánh Windows (Win 7 / 8.1 / 10 / 11), `Deploy-WinPE.cmd`, `AutoWin_Optimizer.ps1`, `AutoWin_InstallSoftwares.ps1`, và `configuration.xml` (Office ODT).
3. **Luồng tải xuống đa luồng (8-Thread Downloader):** Phân tích liên kết (trực tiếp / Fido / Internet Archive / Google Drive), kiểm tra mirror (`probe_mirror`), tải song song 8 luồng và phát sự kiện `AppEvent::DownloadProgress` về cả trang ISO Catalog và Global Download Bar.
4. **Luồng thực thi tiến trình hệ thống (Process Runner):** Chạy `powershell.exe`, `cmd.exe`, `dism.exe`, `robocopy.exe`, `manage-bde.exe` với cờ ẩn cửa sổ `CREATE_NO_WINDOW`, đọc đồng thời `stdout`/`stderr` và đẩy từng dòng log về UI qua `AppEvent::LogLine`.
5. **Luồng quản lý trạng thái UI & bản địa hóa:** Áp dụng bảng màu `ThemePalette` (Dark/Light), ánh xạ ngôn ngữ `tr(lang, vi, en)` cho toàn bộ thành phần, kiểm tra quyền Admin (`ensure_admin`) trước các thao tác thay đổi hệ thống.

## 2.5. Phân tích dữ liệu đầu ra (Output)

- **Giao diện trực quan thời gian thực:** Bảng điều khiển phần cứng, thanh Top Bar 5 trạng thái (`UEFI·GPT·RAM`, `TPM`, `BitLocker`, `Driver ổ cứng`, `DRY-RUN`), thanh Global Download Bar, danh sách lọc tương tác và Console Log có nút `Copy` / `Xóa`.
- **Tệp cấu hình & kịch bản sinh ra:** `Config/ui_prefs.json`, `Config/optimizer_prefs.json`, `DryRun_Staging/Session_*/autounattend.xml`, `Deploy-WinPE.cmd`, `AutoWin_Optimizer.ps1`, `AutoWin_InstallSoftwares.ps1`.
- **Tệp tải về & sao lưu:** File `.iso` trong thư mục đích, bộ cài phần mềm offline, bản sao lưu dữ liệu khách hàng (`AllTech_Backup_*`), bộ cài Custom ISO mới, driver `.inf` đã export.
- **Thay đổi trạng thái hệ thống (khi chạy thật với quyền Admin):** Cấu hình tối ưu Windows, sửa lỗi mạng/Store/máy in, phân vùng mới, USB Boot sẵn sàng khởi động, ổ đĩa giải mã BitLocker.

---

# CHƯƠNG 3. PHÂN TÍCH YÊU CẦU HỆ THỐNG

## 3.1. Mô tả bài toán

Kỹ thuật viên máy tính cần một ứng dụng Desktop chạy trực tiếp trên Windows không cần cài đặt phức tạp, cho phép:
- Nhanh chóng nắm bắt tình trạng phần cứng và các yếu tố cản trở cài Win (UEFI/MBR, TPM 2.0, BitLocker đang khóa, thiếu driver ổ cứng NVMe/Intel RST-VMD).
- Tải ISO Windows tốc độ cao và theo dõi tiến trình tải xuyên suốt ngay cả khi đang thao tác ở màn hình chức năng khác.
- Tự động hóa quá trình cài lại Windows 1-Click (có chế độ Dry-Run để kiểm tra trước), tối ưu hệ thống, cài phần mềm, cài Office, sao lưu/phục hồi dữ liệu và xử lý nhanh 24 lỗi Windows phổ biến.
- Hỗ trợ giao diện Sáng/Tối hài hòa và chuyển đổi song ngữ Việt – Anh để phù hợp với cả kỹ thuật viên trong nước lẫn quốc tế.

## 3.2. Xác định các bên liên quan (Stakeholders)

| Bên liên quan | Vai trò | Nhu cầu & Kỳ vọng chính |
|---|---|---|
| **Kỹ thuật viên sửa chữa máy tính (Primary User)** | Người vận hành chính tại cửa hàng/dịch vụ | Thao tác nhanh 1-Click, ít lỗi, nhẹ máy, có log rõ ràng để kiểm soát từng bước |
| **Quản trị viên IT doanh nghiệp (IT Support)** | Triển khai & bảo trì hàng loạt máy trạm | Tự động hóa cài Win/Office/Driver, tùy biến danh mục JSON, sửa lỗi Share máy in LAN |
| **Người dùng cuối / Khách hàng (End User)** | Chủ sở hữu máy tính được bảo trì | Dữ liệu cá nhân được sao lưu an toàn, máy hoạt động ổn định, không bị cài phần mềm rác |
| **Nhà phát triển / Bảo trì mã nguồn (Developer)** | Xây dựng và mở rộng ứng dụng | Mã nguồn Rust mô-đun hóa rõ ràng, dễ thêm tác vụ sửa lỗi/ISO/phần mềm mới, có test tự động |

## 3.3. Context Diagram (Sơ đồ ngữ cảnh)

```mermaid
flowchart LR
    Tech["Kỹ thuật viên / IT Support"]
    OS["Hệ điều hành Windows\n(Win32, DISM, PowerShell, BCD, Robocopy)"]
    Net["Máy chủ Mạng & CDN\n(Microsoft CDN, Archive.org, MS Catalog)"]
    Storage["Hệ thống lưu trữ\n(Ổ cứng, USB Flash, Thư mục Config/Data)"]

    App["Hệ thống AllTechnician\n(Rust Native Desktop)"]

    Tech -- "Chọn tác vụ, tham số,\nTheme/Ngôn ngữ" --> App
    App -- "Giao diện 16 màn hình,\nTrạng thái, Log, Tiến trình tải" --> Tech

    App -- "Lệnh chẩn đoán, sửa lỗi,\ncài đặt, phân vùng, BitLocker" --> OS
    OS -- "Thông tin phần cứng,\nstdout/stderr, mã thoát" --> App

    App -- "HTTP Range 8 luồng,\nProbe mirror, Tra cứu driver" --> Net
    Net -- "Luồng dữ liệu ISO, gói cài,\nKết quả tìm kiếm" --> App

    App -- "Đọc/ghi JSON, sao lưu dữ liệu,\nghi USB Boot & Custom ISO" --> Storage
    Storage -- "Catalog JSON, file ISO/WIM,\ndữ liệu người dùng" --> App
```

## 3.4. Đặc tả yêu cầu hệ thống (SRS)

### 3.4.1. Yêu cầu chức năng (Functional Requirements)

| Mã YC | Nhóm chức năng | Mô tả yêu cầu |
|---|---|---|
| FR-01 | Quét & Giám sát phần cứng | Tự động quét OS, CPU, RAM, UEFI/GPT, TPM 2.0, BitLocker, Driver ổ cứng khi khởi động và hiển thị trên Top Bar & trang Tổng Quan |
| FR-02 | Cài Win 1-Click (BFOS) | Hỗ trợ chọn ISO/WIM/ESD, đọc danh sách Edition, cấu hình `autounattend.xml`, Bypass Win 11, Dry-Run và cài thật |
| FR-03 | Kho tải ISO & Link trực tiếp | Lọc theo danh mục/từ khóa, kiểm tra mirror, tải 8 luồng, cô lập thanh tiến trình theo đúng ISO đang tải và hiển thị trên thanh Global Download Bar |
| FR-04 | Tối Ưu & Phần Mềm | Cấu hình & lưu 19 tinh chỉnh tối ưu Windows; chọn, cài đặt tự động hoặc tải offline 44 phần mềm |
| FR-05 | Office Toolkit | Tải & cài Office từ Microsoft CDN (ODT), kiểm tra bản quyền, sửa lỗi nhanh QuickRepair/Icon/KMS |
| FR-06 | Custom ISO Builder | Tạo file ISO Windows tùy biến có nhúng Driver, `autounattend.xml` và script hậu cài đặt |
| FR-07 | Quản lý Driver | Quét thiết bị PnP, lọc thiết bị lỗi/thiếu driver, tra cứu Microsoft Update Catalog, Backup/Restore INF |
| FR-08 | Sức khỏe Phần cứng & Dọn rác | Theo dõi RAM Win32 Native, giải phóng RAM, Test RAM nhanh, quét SMART ổ cứng, dọn rác 7 danh mục |
| FR-09 | Sửa Lỗi Windows (24 tác vụ) | Lọc nhanh và chạy 1-Click 24 tác vụ sửa mạng, Store, âm thanh, USB Token, SFC/DISM, gỡ bloatware |
| FR-10 | Sao Lưu & Phục Hồi | Sao lưu/phục hồi 8 thư mục người dùng bằng Robocopy `/MT:8` và tạo System Restore Point |
| FR-11 | Phân vùng, Máy in, USB, Bản quyền, BitLocker | Quản lý tách/mở rộng/xóa phân vùng; quản lý 41 driver máy in & fix Share LAN; tạo USB Boot; kiểm tra/dọn KMS; giải mã BitLocker |
| FR-12 | Cài Đặt, Theme & Song ngữ | Chuyển đổi Dark/Light Mode, Tiếng Việt/English, bật/tắt Dry-Run, đổi thư mục tải ISO mặc định và lưu bền vững |

### 3.4.2. Yêu cầu phi chức năng (Non-Functional Requirements)

| Mã YC | Tiêu chí | Chỉ tiêu cụ thể |
|---|---|---|
| NFR-01 | Hiệu năng & Dung lượng | Tệp `.exe` độc lập < 15 MB (thực tế: **12.02 MB**), khởi động < 1 giây, UI duy trì mượt mà không đóng băng khi chạy tác vụ nền |
| NFR-02 | An toàn & Phân quyền | Tự động yêu cầu UAC Administrator ở bản Release; mặc định bật `DRY-RUN` cho Cài Win; chỉ cho phép chọn USB Removable khi tạo USB Boot |
| NFR-03 | Khả dụng & Trải nghiệm | Bố cục 2 cột có rãnh ngăn và `clip_rect` chống tràn, không dư khoảng trống, hỗ trợ tối thiểu độ phân giải `1080×680` |
| NFR-04 | Khả năng bảo trì & Mở rộng | Tách biệt rõ 4 tầng mã nguồn; cho phép cập nhật danh mục ISO/Phần mềm qua file JSON ngoài mà không cần biên dịch lại |
| NFR-05 | Khả năng kiểm thử | Có bộ test tự động (`cargo test`) chạy an toàn không ảnh hưởng hệ thống thật |

## 3.5. Phạm vi và ràng buộc

- **Hệ điều hành mục tiêu:** Windows 10 / Windows 11 (64-bit). Một số tính năng hệ thống sâu (`manage-bde`, `bcdedit`, `diskpart`, `dism`, `pnputil`) yêu cầu quyền **Administrator**.
- **Kết nối Internet:** Cần thiết cho các tính năng tải ISO, tải phần mềm/Office từ CDN và tra cứu Microsoft Update Catalog; các tính năng sửa lỗi cục bộ, sao lưu, kiểm tra phần cứng, chia ổ, BitLocker hoạt động hoàn toàn offline.
- **Công cụ đóng gói Custom ISO độc lập:** Tính năng **Custom ISO Builder** sử dụng bộ đóng gói chuẩn **ISO 9660 Level 3 + Joliet + El Torito Dual-Boot (BIOS + UEFI)** viết thuần bằng Rust (`src/services/iso_writer.rs`), hoạt động độc lập hoàn toàn không cần cài Windows ADK hay `oscdimg.exe`.

---

# CHƯƠNG 4. ĐẶC TẢ VÀ THIẾT KẾ HỆ THỐNG

## 4.1. Biểu đồ Use Case

```mermaid
flowchart LR
    Tech(["Kỹ thuật viên"])

    subgraph AllTechnician["Hệ thống AllTechnician"]
        UC1["UC01: Quét & xem cấu hình phần cứng"]
        UC2["UC02: Tải ISO Windows 8 luồng & Dán link"]
        UC3["UC03: Cài Win 1-Click (Dry-Run / Real)"]
        UC4["UC04: Tối ưu Windows & Cài 44 Phần mềm"]
        UC5["UC05: Cài & Sửa lỗi Microsoft Office"]
        UC6["UC06: Đóng gói Custom ISO"]
        UC7["UC07: Quét, Backup & Cài Driver"]
        UC8["UC08: Kiểm tra Ổ cứng, RAM & Dọn rác"]
        UC9["UC09: Chạy 24 tác vụ Sửa lỗi Windows"]
        UC10["UC10: Sao lưu & Phục hồi dữ liệu"]
        UC11["UC11: Quản lý Phân vùng / USB Boot / BitLocker"]
        UC12["UC12: Quản lý Máy in & Bản quyền/KMS"]
        UC13["UC13: Cấu hình Giao diện Sáng-Tối & VI/EN"]
    end

    Tech --> UC1
    Tech --> UC2
    Tech --> UC3
    Tech --> UC4
    Tech --> UC5
    Tech --> UC6
    Tech --> UC7
    Tech --> UC8
    Tech --> UC9
    Tech --> UC10
    Tech --> UC11
    Tech --> UC12
    Tech --> UC13
```

## 4.2. Biểu đồ hoạt động (Activity Diagram)

Luồng hoạt động tiêu biểu cho nghiệp vụ **Cài Win 1-Click (BFOS)** kết hợp kiểm tra an toàn:

```mermaid
flowchart TD
    Start(["Bắt đầu"]) --> ChooseISO["Chọn file ISO / WIM / ESD"]
    ChooseISO --> Inspect["Đọc danh sách phiên bản Windows\n(DISM /Get-WimInfo)"]
    Inspect --> Config["Cấu hình: Edition, Tài khoản Local,\nBypass Win 11, Tối ưu & Phần mềm"]
    Config --> CheckDry{"Chế độ DRY-RUN\nđang bật?"}

    CheckDry -- "Có (An toàn)" --> DryStage["Tạo thư mục DryRun_Staging\nSinh autounattend.xml, Deploy-WinPE.cmd\nvà các script hậu cài đặt"]
    DryStage --> ReportDone["Hiển thị nhật ký & Hộp thoại hoàn tất"]

    CheckDry -- "Không (Cài thật)" --> CheckAdmin{"Có quyền\nAdministrator?"}
    CheckAdmin -- "Không" --> WarnAdmin["Hiện thông báo yêu cầu quyền Admin"]
    WarnAdmin --> End(["Kết thúc"])

    CheckAdmin -- "Có" --> PrepBFOS["Chuẩn bị vùng đệm AUTOWIN_BFOS\n(Tự tách từ C: nếu chỉ có 1 ổ)"]
    PrepBFOS --> Inject["Chép bộ cài, sinh autounattend.xml,\nbơm Storage/VMD/NVMe driver vào boot.wim"]
    Inject --> SetBCD["Đăng ký BCD /bootsequence chạy WinPE 1 lần"]
    SetBCD --> ReportDone
    ReportDone --> End
```

## 4.3. Biểu đồ tuần tự (Sequence Diagram)

Biểu đồ tuần tự cho luồng **Tải ISO 8 luồng và theo dõi liên tục qua Global Download Bar**:

```mermaid
sequenceDiagram
    actor User as Kỹ thuật viên
    participant UI as IsoCatalog View / App Shell
    participant App as AllTechnicianApp
    participant RT as Tokio Async Runtime
    participant DL as Downloader Service (8 Luồng)

    User->>UI: Chọn ISO & bấm "Tải ISO (8 Luồng)"
    UI->>App: start_download(url, file_name, item_id, title)
    App->>App: Cập nhật iso_dl_target_id & global_dl (active=true)
    App->>RT: spawn(download_file)
    RT->>DL: Gửi HTTP HEAD / Range Requests (8 luồng)

    loop Trong khi đang tải
        DL-->>App: AppEvent::DownloadProgress(percent, speed, status)
        App->>UI: Cập nhật ProgressBar đúng ISO đang tải\n& cập nhật Global Download Bar dưới Top Bar
        User->>UI: Chuyển sang trang khác (VD: Sửa Lỗi Windows)
        UI-->>User: Vẫn hiển thị Global Download Bar liên tục
    end

    alt Tải thành công
        DL-->>App: AppEvent::DownloadFinished(Ok(path))
        App->>UI: Đánh dấu hoàn tất (100%), gán sẵn ISO cho Cài Win 1-Click & hiện popup
    else Người dùng bấm Hủy hoặc Lỗi mạng
        User->>UI: Bấm "Hủy" (trên ISO hoặc Global Download Bar)
        UI->>DL: Đặt AtomicBool cancel = true
        DL-->>App: AppEvent::DownloadFinished(Err(reason))
        App->>UI: Xóa trạng thái tải & hiển thị thông báo
    end
```

## 4.4. Biểu đồ trạng thái (State Diagram)

Vòng đời trạng thái của một tác vụ tải xuống toàn cục (`GlobalDownloadState`):

```mermaid
stateDiagram-v2
    [*] --> Idle: Khởi động ứng dụng (global_dl = None)
    Idle --> Active: Người dùng bắt đầu tải ISO / Phần mềm / Office
    Active --> Active: Nhận DownloadProgress / LogLine\n(cập nhật % và tốc độ)
    Active --> Completed: Tải thành công (finished = true, 100%)
    Active --> Failed: Lỗi mạng hoặc người dùng bấm Hủy (failed = true)
    Completed --> Idle: Người dùng bấm nút Đóng (✕)
    Failed --> Idle: Người dùng bấm nút Đóng (✕)
    Completed --> Active: Bắt đầu tác vụ tải mới
    Failed --> Active: Bắt đầu tác vụ tải mới
```

## 4.5. Biểu đồ lớp (Class Diagram)

```mermaid
classDiagram
    class AllTechnicianApp {
        +Arc~Runtime~ rt
        +CatalogStore store
        +AppThemeMode theme_mode
        +AppLanguage lang
        +NavPage current_page
        +HardwareInfo hardware
        +bool is_dry_run
        +Option~GlobalDownloadState~ global_dl
        +Option~ActiveDialog~ active_dialog
        +update(ctx, frame)
        +drain_events()
        +render_top_bar(ctx, p)
        +render_download_bar(ctx, p)
        +render_sidebar(ctx, p)
        +ensure_admin(feature) bool
    }

    class CatalogStore {
        -PathBuf base_dir
        +load_branding() BrandingConfig
        +load_iso_catalog() Vec~IsoCatalogItem~
        +load_software_catalog() Vec~SoftwareItem~
        +load_optimizer_options() OptimizerOptions
        +load_ui_prefs() UiPrefs
        +save_ui_prefs(prefs)
    }

    class HardwareInfo {
        +String firmware_type
        +String partition_style
        +f64 total_ram_gb
        +bool has_tpm20
        +usize bitlocker_encrypted_count
        +bool storage_driver_ok
        +header_hardware_badge() String
        +tpm_short_badge_i18n(is_en) String
        +bitlocker_short_badge_i18n(is_en) String
        +storage_driver_short_badge_i18n(is_en) String
    }

    class GlobalDownloadState {
        +bool active
        +bool finished
        +bool failed
        +String title
        +String status_text
        +Option~f32~ percent
        +NavPage source_page
    }

    class IsoCatalogItem {
        +String id
        +String title
        +String architecture
        +String size
        +Vec~String~ categories
        +Vec~IsoMirror~ mirrors
    }

    class ReinstallPlan {
        +String source_image_path
        +i32 image_index
        +String target_drive
        +bool is_dry_run
        +bool bypass_win11_requirements
        +bool create_local_account
    }

    AllTechnicianApp *-- CatalogStore
    AllTechnicianApp *-- HardwareInfo
    AllTechnicianApp *-- GlobalDownloadState
    AllTechnicianApp o-- IsoCatalogItem
    AllTechnicianApp *-- ReinstallPlan
```

## 4.6. Mô hình cơ sở dữ liệu và từ điển dữ liệu

Ứng dụng sử dụng kiến trúc **File-Based JSON Data Store** (không cần cài đặt DBMS ngoài), kết hợp dữ liệu nhúng mặc định (`include_str!`) và ghi đè linh hoạt tại thư mục `Config/` và `Data/` cạnh tệp `.exe`.

```mermaid
erDiagram
    ISO_CATALOG_ITEM ||--|{ ISO_MIRROR : "có nhiều máy chủ tải"
    UI_PREFS {
        string language "vi | en"
        bool dark_mode "true | false"
        bool dry_run_mode "true | false"
    }
    ISO_CATALOG_ITEM {
        string id PK
        string title
        string badge
        string architecture
        string size
        string build
        string file_name
    }
    ISO_MIRROR {
        string name
        string url
        string speed_tag
    }
    SOFTWARE_ITEM {
        string id PK
        string name
        string category
        string winget_id
        string direct_url
        bool is_selected
    }
    OPTIMIZER_OPTIONS {
        bool enable_network_sharing
        bool show_this_pc_desktop
        bool disable_copilot_and_bing
        bool enable_dot_net35
    }
```

### Từ điển dữ liệu chính

| Tệp / Thực thể | Đường dẫn lưu trữ | Mô tả các trường quan trọng |
|---|---|---|
| `UiPrefs` | `Config/ui_prefs.json` | `language` (`Vi`/`En`), `dark_mode` (`bool`), `dry_run_mode` (`bool`) |
| `BrandingConfig` | `Config/branding.json` | `appTitle` (`"AllTechnician"`), `subtitle`, thông tin nhận diện |
| `OptimizerOptions` | `Config/optimizer_prefs.json` | 19 cờ `bool` cho các tinh chỉnh Registry/Windows (LAN share, This PC, Copilot, .NET 3.5...) |
| `IsoCatalogItem` | `Data/iso_catalog.json` | `id`, `title`, `badge`, `badgeEn`, `summary`, `summaryEn`, `highlights[]`, `highlightsEn[]`, `architecture`, `size`, `build`, `fileName`, `categories[]`, `mirrors[]` (19 bản ISO song ngữ VI/EN) |
| `SoftwareItem` | `Data/software_catalog.json` | `id`, `name`, `category`, `categoryEn`, `description`, `descriptionEn`, `wingetId`, `directUrl`, `silentArgs`, `isSelected` (44 phần mềm song ngữ VI/EN) |
| `RepairTaskMeta` | Hằng số tĩnh trong `windows_repair.rs` | `key`, `category`, `category_en`, `title`, `title_en`, `description`, `description_en` (24 tác vụ) |

---

# CHƯƠNG 5. THIẾT KẾ GIAO DIỆN, KIỂM THỬ VÀ ĐÁNH GIÁ

## 5.1. Kiến trúc tổng thể của UI Prototype

Giao diện của **AllTechnician** được tổ chức theo cấu trúc **App Shell 4 vùng cố định**:
1. **Top Status Bar (`54px`):** Nền màu nhấn riêng biệt (Dark: `#16223A`, Light: `#1B365D`), hiển thị tên ứng dụng `AllTechnician`, 5 thanh trạng thái dạng pill đồng nhất chiều cao `28px` (`UEFI·GPT·RAM`, `TPM`, `BitLocker`, `Driver ổ cứng`, `DRY-RUN`), cùng cụm điều khiển bên phải (`☀ Sáng / 🌙 Tối`, `🌐 VI / EN`, `⚙ Cài Đặt`).
2. **Global Download Bar (`38px`, tự ẩn khi rảnh):** Nằm ngay bên dưới Top Bar, tự động xuất hiện khi có tiến trình tải ISO / Phần mềm / Office, giúp theo dõi `%`, tốc độ và hủy tác vụ từ bất kỳ màn hình nào.
3. **Left Sidebar (`228px`):** Chia rõ 2 nhóm nghiệp vụ (`CÀI ĐẶT WINDOWS` gồm 6 mục, `CÔNG CỤ KỸ THUẬT` gồm 9 mục) và thanh trạng thái quyền Administrator ở chân trang.
4. **Central Content Panel:** Hiển thị nội dung màn hình đang chọn, áp dụng hệ thống thành phần tái sử dụng trong `src/ui/components.rs` (`split_two_pane`, `equal_grid_row`, `card`, `uniform_card`, `path_picker_row`, `action_item_card`, `console_panel_i18n`).

## 5.2. Thiết kế các chức năng chính

Toàn bộ 16 màn hình được chuẩn hóa theo bố cục 2 cột trái–phải (`split_two_pane`) hoặc lưới đều (`equal_grid_row`):
- **Nhóm Cài Đặt Windows:**
  - *Tổng Quan & Cấu Hình:* 4 thẻ KPI cân bằng chiều cao, thông tin chi tiết hệ thống và nút truy cập nhanh.
  - *Cài Win 1-Click:* Cột trái cấu hình nguồn ISO, Edition, Bypass Win 11, tài khoản Local; cột phải theo dõi thanh tiến trình & Console Log.
  - *Kho ISO & Dán Link:* Thanh lọc chip danh mục + khung dán link phía trên; cột trái danh sách 19 ISO có badge `⬇ xx%` trên đúng ISO đang tải; cột phải chi tiết thông số, chọn mirror và thanh tiến trình cô lập theo từng ISO.
  - *Tối Ưu & Phần Mềm:* Chuyển đổi 2 tab (19 tinh chỉnh tối ưu & 44 phần mềm), xem trước script và chạy trực tiếp.
  - *Cài & Sửa Lỗi Office / Custom ISO Builder:* Giao diện cấu hình rõ ràng bên trái, Console Log thời gian thực bên phải.
- **Nhóm Công Cụ Kỹ Thuật (Toolkit):**
  - *Quét & Cài Driver, Ổ Cứng · RAM & Dọn Rác, Sửa Lỗi Windows (24 tác vụ), Sao Lưu & Phục Hồi, Chia Ổ & Phân Vùng, Máy In & Share LAN, Tạo USB Boot, Gỡ Crack & Bản Quyền, Tắt BitLocker:* Thống nhất mô hình **Điều khiển bên trái (có thanh cuộn độc lập) — Nhật ký thực thi bên phải (cố định chiều cao)**.
- **Trang Cài Đặt (`Settings`):** Quản lý tập trung giao diện Sáng/Tối, Ngôn ngữ VI/EN, chế độ Dry-Run, thư mục tải ISO mặc định và tóm tắt trạng thái hệ thống.

## 5.3. Thiết kế mô hình dữ liệu và cơ chế lưu trữ mô phỏng

- **Cơ chế Fallback 2 lớp (`CatalogStore`):** Khi khởi chạy, ứng dụng ưu tiên đọc tệp cấu hình JSON ở `Config/` và `Data/` bên cạnh `AllTechnician.exe`. Nếu chưa tồn tại (lần chạy đầu tiên hoặc chạy bản portable 1 file), ứng dụng tự động nạp dữ liệu nhúng sẵn trong binary (`include_str!`) mà không báo lỗi.
- **Lưu trữ mô phỏng (Dry-Run Staging):** Khi chế độ `DRY-RUN` được bật ở Cài Win 1-Click, toàn bộ sản phẩm đầu ra (`autounattend.xml`, `Deploy-WinPE.cmd`, `PostInstall\*`) được ghi vào thư mục cô lập `DryRun_Staging/Session_<timestamp>/` để kỹ thuật viên kiểm tra trước mà không chạm vào phân vùng hệ thống.
- **Lưu cấu hình người dùng tức thì:** Mọi thay đổi về Theme, Ngôn ngữ, Dry-Run hoặc 19 tùy chọn tối ưu được tuần tự hóa sang JSON ngay khi người dùng thao tác.

## 5.4. Thiết kế cơ chế thông báo và nhật ký

- **Console Log thời gian thực (`console_panel_i18n`):** Có mặt trên toàn bộ các màn hình thực thi lệnh, tự cuộn xuống dòng mới nhất (`stick_to_bottom(true)`), dùng font monospace (`Consolas`), hỗ trợ nút **`📋 Copy`** (chép toàn bộ log vào Clipboard qua `arboard`) và **`🗑 Xóa / Clear`**, tự giới hạn bộ đệm tối đa 2.000 dòng để chống tràn RAM.
- **Thanh tiến trình tải toàn cục (`GlobalDownloadState`):** Cập nhật liên tục ở mọi trang khi tải ISO/Phần mềm/Office.
- **Hệ thống hộp thoại Modal (`src/ui/dialogs.rs`):** Gồm 6 loại hộp thoại song ngữ VI/EN (Thông báo kết quả/lỗi, Xem trước Script/XML, Cảnh báo TPM Win 11, Cảnh báo Intel RST/VMD, Nhập tài khoản máy in LAN, Tạo cổng in Local UNC).

## 5.5. Nguyên tắc thiết kế giao diện và tổ chức màn hình

1. **Đồng bộ màu sắc qua `ThemePalette`:** Toàn bộ màu nền, viền, chữ, badge và nút bấm đều lấy từ `DARK_PALETTE` và `LIGHT_PALETTE` trong `src/ui/theme.rs`, không hardcode màu rời rạc trong từng màn hình.
2. **Chống tràn & chống dư khoảng trống:**
   - Dùng `split_two_pane` với `clip_rect` nghiêm ngặt và rãnh ngăn `14px` để cột trái không bao giờ đè sang cột phải.
   - Các hàng có nút căn phải (`path_picker_row`, `action_item_card`, danh sách kết quả Driver/Máy In) sử dụng `allocate_ui_with_layout(Vec2::new(avail_w, height), Layout::right_to_left(Align::Min/Center), ...)` để khóa chiều cao vừa khít nội dung, triệt tiêu hoàn toàn hiện tượng khoảng trống thừa của `egui`.
3. **Song ngữ toàn diện:** Mọi nhãn, nút, tiêu đề, badge, mô tả 24 tác vụ sửa lỗi và hộp thoại đều đi qua hàm `tr(lang, vi, en)` trong `src/ui/i18n.rs`.

## 5.10. Kiểm thử và đánh giá UI Prototype

Ứng dụng đã được kiểm thử toàn diện bằng **2 lớp kiểm thử** (chi tiết xem tại [TEST_CASES.md](TEST_CASES.md)):

1. **Kiểm thử tự động bằng `cargo test` (`src/tests.rs` — 17 bài test):**
   - **Kết quả:** **17 / 17 PASS** (`0 failed`, thời gian `26.26s`).
   - Đã xác minh thực tế trên Windows 11 Pro: nạp 19 ISO & 44 phần mềm, chuyển Theme/i18n, Win32 RAM Snapshot, quét phần cứng, sinh `autounattend.xml` 3 nhánh Windows, chạy Dry-Run Cài Win 1-Click, kiểm tra 24 tác vụ Sửa Lỗi song ngữ, Robocopy sao lưu thử, quét 166 thiết bị PnP, SMART ổ cứng, 2 thanh RAM + Test RAM 32 MB, 2 phân vùng, BitLocker, 41 driver máy in, USB Boot và kiểm tra bản quyền Windows/Office.
2. **Kiểm thử giao diện & kịch bản người dùng (60 Test Case `TC-01` → `TC-60`):**
   - Đã khắc phục triệt để lỗi dư khoảng trống ở **Sửa Lỗi Windows**, **Sao Lưu & Phục Hồi**, **Driver Manager** và **Printer Toolkit**.
   - Đã khắc phục lỗi thanh tiến trình tải ISO hiển thị trùng sang các ISO khác và bổ sung thanh theo dõi tải toàn cục dưới Top Bar.
   - Biên dịch bản Release thành công (`0` lỗi, `0` cảnh báo), tệp thực thi [AllTechnician.exe](target/release/AllTechnician.exe) đạt dung lượng **12.02 MB**.

---

# CHƯƠNG 6. KẾT LUẬN VÀ HƯỚNG PHÁT TRIỂN

## 6.1. Kết quả đạt được

- Hoàn thiện việc chuyển đổi và nâng cấp ứng dụng **AllTechnician** sang **Rust Native** với tệp thực thi độc lập duy nhất (~12 MB), khởi động nhanh, nhẹ tài nguyên và không phụ thuộc runtime ngoài.
- Triển khai đầy đủ **16 màn hình chức năng** và **18 module dịch vụ** bao phủ trọn vẹn quy trình cài đặt, bảo trì và cứu hộ Windows cho kỹ thuật viên.
- Hoàn thiện giao diện hiện đại, đồng bộ màu sắc **Sáng / Tối**, **song ngữ Việt / Anh 100%**, Top Bar có màu nhấn riêng với 5 chỉ báo phần cứng trực quan và thanh theo dõi tiến trình tải toàn cục.
- Xây dựng bộ **17 bài test tự động** (`17/17 PASS`) cùng tài liệu **60 Test Case** (`TEST_CASES.md`) đảm bảo độ tin cậy cao khi phát triển và bảo trì.

## 6.2. Hạn chế

- Các tác vụ can thiệp sâu ở mức phân vùng thật (Cài Win Real Mode, chia/xóa phân vùng, ghi USB Boot thật) cần môi trường máy ảo (VM) hoặc USB vật lý để kiểm thử hồi quy tự động.

## 6.3. Hướng phát triển

1. **Quản lý hàng đợi tải xuống (Multi-Download Queue):** Cho phép tải song song nhiều tệp ISO/Phần mềm, tạm dừng/tiếp tục (*Pause/Resume*) và tự động kiểm tra mã băm SHA-256 sau khi tải xong.
2. **Cập nhật danh mục trực tuyến (Remote Catalog Sync):** Tự động đồng bộ danh sách link ISO, mirror và phần mềm mới nhất từ máy chủ trung tâm/GitHub.
3. **Xuất báo cáo kỹ thuật (Technician Report Export):** Xuất biên bản kiểm tra tình trạng máy (Cấu hình, SMART ổ cứng, RAM, Driver, Bản quyền) ra định dạng HTML/PDF để gửi cho khách hàng.
