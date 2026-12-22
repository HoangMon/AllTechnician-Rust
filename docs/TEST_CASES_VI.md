# Bộ Test Case & Kết Quả Kiểm Thử — AllTechnician (Rust)

- **Ngày kiểm thử:** 2026-12-14
- **Môi trường kiểm thử tự động:** Windows 11 Pro · Intel Core i7-11800H · 15.6 GB RAM · UEFI / GPT
- **Bộ test tự động:** [src/tests.rs](src/tests.rs) (`cargo test -- --nocapture --test-threads=1`)
- **Kết quả chạy tự động:** **17 / 17 PASS** (`0 failed`, thời gian chạy `26.26s`)

---

## 1. Tóm Tắt Kết Quả Kiểm Thử Tự Động (`cargo test`)

| # | Tên bài test tự động | Phạm vi kiểm tra | Kết quả thực tế trên máy | Trạng thái |
|---|---|---|---|---|
| 1 | `test_01_catalog_and_branding_loading` | Nạp `branding.json`, `iso_catalog.json`, `software_catalog.json`, kiểm tra không chứa `"Rust Edition"` | 19 ISO, 44 phần mềm, branding=`AllTechnician` | **PASS** |
| 2 | `test_02_ui_theme_and_i18n_preferences` | Palette Sáng/Tối, màu nhấn Top Bar riêng, `tr(Vi/En)`, serialize/deserialize `UiPrefs` | Đúng màu, đúng song ngữ, lưu/đọc JSON chuẩn | **PASS** |
| 3 | `test_03_hardware_badges_i18n` | Badge `UEFI·GPT·RAM`, `TPM`, `BitLocker` (Tắt/Bật nhiều ổ), `Driver ổ cứng` song ngữ VI/EN | Đúng nhãn cho cả VI và EN | **PASS** |
| 4 | `test_04_win32_native_ram_snapshot` | API Win32 Native `GlobalMemoryStatusEx` | `10.54 / 15.64 GB (67%)` | **PASS** |
| 5 | `test_05_hardware_scanner_live` | Quét phần cứng thực tế (OS, CPU, RAM, UEFI/GPT, TPM, BitLocker, Storage) | `Windows 11 Pro`, `i7-11800H`, `15.6GB`, `UEFI/GPT` | **PASS** |
| 6 | `test_06_unattend_xml_generation_all_windows_branches` | Sinh `autounattend.xml` cho 3 nhánh: Win 11 (Bypass TPM/RAM/BitLocker), Win 8.1, Win 7 | Đủ thẻ `<unattend>`, `BypassTPMCheck`, `PreventDeviceEncryption`, tài khoản Local | **PASS** |
| 7 | `test_07_optimizer_and_software_script_generators` | Sinh script `AutoWin_Optimizer.ps1`, `AutoWin_InstallSoftwares.ps1`, script Tải Offline | Sinh script PowerShell hợp lệ, không rỗng | **PASS** |
| 8 | `test_08_reinstall_engine_dry_run_end_to_end` | Chạy trọn quy trình Cài Win 1-Click ở chế độ **Dry-Run** trong thư mục tạm | Hoàn tất (4 bước tiến trình), sinh đủ `autounattend.xml` & `Deploy-WinPE.cmd` | **PASS** |
| 9 | `test_09_windows_repair_24_tasks_bilingual_integrity` | Kiểm tra toàn bộ 24 tác vụ Sửa Lỗi Windows (key duy nhất + đủ VI/EN) | Đủ 24/24 tác vụ, không trùng key, đủ tiêu đề/mô tả VI & EN | **PASS** |
| 10 | `test_10_backup_candidates_and_restore_roundtrip_temp` | Danh sách 8 thư mục sao lưu + chạy Robocopy sao lưu thử trong thư mục tạm | Đủ 8 thư mục chuẩn + Robocopy sao lưu thành công | **PASS** |
| 11 | `test_11_driver_manager_scan_readonly` | Quét thiết bị PnP thực tế trên Windows | Quét được `166` thiết bị PnP | **PASS** |
| 12 | `test_12_hardware_health_readonly_scans` | Quét SMART ổ cứng, thanh RAM, danh mục dọn rác + Test RAM nhanh 32 MB | `1` ổ đĩa, `2` thanh RAM, `7` nhóm rác, Test RAM 32 MB OK | **PASS** |
| 13 | `test_13_partition_manager_scan_readonly` | Quét phân vùng ổ đĩa | Quét được `2` phân vùng (có ổ `C:`) | **PASS** |
| 14 | `test_14_bitlocker_scan_readonly` | Quét trạng thái BitLocker các phân vùng | Quét được `2` phân vùng | **PASS** |
| 15 | `test_15_printer_toolkit_readonly` | CSDL Driver máy in + quét máy in đang cài | `41` driver hãng trong DB, `0` máy in đang cài | **PASS** |
| 16 | `test_16_usb_boot_scan_readonly` | Quét ổ USB Flash đang cắm | Quét xong an toàn (`0` USB đang cắm) | **PASS** |
| 17 | `test_17_license_and_office_inspect_readonly` | Kiểm tra bản quyền Windows (`slmgr`) & Office (OSPP/ClickToRun) | Windows Pro `Licensed (permanently activated)`, Office sạch (đã cài) | **PASS** |
| 18 | `test_18_catalog_json_english_fields_complete` | Xác minh 19 ISO & 44 phần mềm đều có đủ trường tiếng Anh (`badgeEn`, `summaryEn`, `highlightsEn`, `categoryEn`, `descriptionEn`) | Sẵn sàng chạy (`cargo test`) | **Added** |
| 19 | `test_19_pure_rust_bootable_iso_writer` | Đóng gói thử ISO chuẩn ISO 9660 + Joliet + El Torito Dual-Boot (BIOS + UEFI) thuần Rust trong thư mục tạm | Sẵn sàng chạy (`cargo test`) | **Added** |

> **Lưu ý về quyền Administrator:** Khi chạy `cargo test` ở terminal thường (không nâng quyền Admin), các lệnh hệ thống như `manage-bde` / `Get-Tpm` có thể không trả về thông tin chi tiết. Khi chạy file [AllTechnician.exe](target/release/AllTechnician.exe) bản Release, manifest `requireAdministrator` tự động yêu cầu quyền Admin để đọc đầy đủ TPM 2.0, BitLocker và Driver ổ cứng.

---

## 2. Danh Sách Chi Tiết Test Case Cho Tất Cả Chức Năng Trong App

### A. Khung Ứng Dụng, Top Bar, Sidebar, Theme & Ngôn Ngữ

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-01 | Khởi chạy & tiêu đề cửa sổ | Mở `AllTechnician.exe` | Tiêu đề là `AllTechnician` (không có chữ `Rust Edition`), icon sắc nét, font tiếng Việt không lỗi dấu | Manual | Verified |
| TC-02 | Top Bar màu nhấn riêng & status pill đồng bộ | Quan sát thanh Top Bar trên cùng | Thanh trên cùng có nền màu nhấn riêng; 5 pill (`UEFI·GPT·RAM`, `TPM`, `BitLocker`, `Driver ổ cứng`, `DRY-RUN`) cùng chiều cao `28px`, viền đều nhau | Manual | Verified |
| TC-03 | Điều hướng nhanh từ Top Bar | Bấm vào từng pill: `UEFI·GPT`, `TPM`, `BitLocker`, `Driver ổ cứng` | Nhảy đúng về: Tổng Quan, Cài Win 1-Click, Tắt BitLocker, Quét & Cài Driver | Manual | Verified |
| TC-04 | Chuyển chế độ Dry-Run / Cài Thật | Bấm vào pill `🛡 DRY-RUN` trên Top Bar | Chuyển sang `⚠ CÀI THẬT` (màu đỏ), lưu vào `Config/ui_prefs.json`, bấm lại về `🛡 DRY-RUN` | Auto + Manual | PASS |
| TC-05 | Chuyển chế độ Sáng / Tối | Bấm nút `☀ Sáng` / `🌙 Tối` trên Top Bar hoặc trong trang Cài Đặt | Toàn bộ 16 màn hình, Sidebar, Card, Console, Dialog đổi màu đồng bộ, lưu lại sau khi khởi động lại app | Auto + Manual | PASS |
| TC-06 | Chuyển ngôn ngữ Tiếng Việt / English | Bấm nút `🌐 VI` / `🌐 EN` trên Top Bar hoặc trong trang Cài Đặt | Toàn bộ 16 màn hình, Top Bar, Sidebar, 24 tác vụ Sửa Lỗi, Dialog, Console, Badge đổi sang English/Tiếng Việt 100%, lưu lại sau khi mở lại | Auto + Manual | PASS |
| TC-07 | Thanh tiến trình tải toàn cục (Global Download Bar) | Bắt đầu tải 1 ISO / Phần mềm / Office rồi chuyển sang màn hình khác (VD: Home, Sửa Lỗi) | Thanh `global_download_bar` hiện cố định ngay dưới Top Bar, cập nhật `%` / trạng thái liên tục; có nút `↗ Xem`, `⏹ Hủy` (ISO), `✕` (khi xong) | Manual | Verified |
| TC-08 | Chặn tính năng nguy hiểm khi chưa có quyền Admin | Chạy không có quyền Admin và bấm tác vụ yêu cầu Admin | Hiện hộp thoại cảnh báo quyền Administrator (song ngữ VI/EN), không crash | Manual | Verified |
| TC-09 | Kiểm tra chống tràn / không dư khoảng trống | Mở lần lượt 16 màn hình, thu nhỏ cửa sổ về kích thước tối thiểu `1080×680` | Không có thẻ bị kéo giãn khoảng trống thừa (Sửa Lỗi Windows, Sao Lưu & Phục Hồi, Driver, Máy In), không đè chữ giữa cột trái & cột phải | Manual | Verified |

---

### B. Màn Hình 1: Tổng Quan & Cấu Hình (`Home`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-10 | Hiển thị cấu hình máy | Mở trang Tổng Quan | Không còn banner `All Technician Rust Native`; hiện đủ 4 thẻ KPI (OS, CPU/RAM, Firmware/TPM, Ổ cứng) + thông tin chi tiết | Auto + Manual | PASS |
| TC-11 | Quét lại phần cứng | Bấm `🔄 Quét Lại Phần Cứng` | Hiện trạng thái đang quét, cập nhật lại thông tin phần cứng & Top Bar không làm treo UI | Auto + Manual | PASS |
| TC-12 | Nút truy cập nhanh | Bấm `💿 Cài Win 1-Click`, `⬇ Kho Tải ISO`, các thẻ chức năng nhanh | Điều hướng chính xác sang trang tương ứng | Manual | Verified |

---

### C. Màn Hình 2: Cài Win 1-Click (`Reinstall`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-13 | Chọn & đọc thông tin file ISO/WIM/ESD | Bấm `📂 Chọn File`, chọn file `.iso` / `.wim` / `.esd` | Tự động mount/đọc danh sách phiên bản Windows (Home, Pro, LTSC...) vào dropdown | Manual | Verified |
| TC-14 | Tùy chọn Bypass Win 11 & Tài khoản Local | Bật Bypass TPM/RAM/SecureBoot, nhập tên tài khoản Local, bấm `👁 Xem autounattend.xml` | Mở modal hiển thị XML hợp lệ có `BypassTPMCheck`, `PreventDeviceEncryption`, `<LocalAccount>` | Auto | PASS |
| TC-15 | Cảnh báo TPM Win 11 & Intel RST/VMD | Bấm các nút hướng dẫn/cảnh báo tương thích | Mở đúng dialog tương ứng, hiển thị song ngữ VI/EN | Manual | Verified |
| TC-16 | Chạy mô phỏng Dry-Run | Đảm bảo đang ở `🛡 DRY-RUN`, bấm `🚀 Bắt Đầu Cài Đặt` | Tạo thư mục `DryRun_Staging/Session_...` với đủ `autounattend.xml`, `Deploy-WinPE.cmd`, script tối ưu; **không** chạm vào ổ C: hay BCD | Auto | PASS |
| TC-17 | Chạy Cài Thật (Real Mode) | Tắt Dry-Run (chỉ test trên máy ảo/máy test), chọn ISO hợp lệ, chạy | Tách/dùng vùng đệm `AUTOWIN_BFOS`, nạp `boot.wim`, bơm driver NVMe/VMD, tạo `/bootsequence` chạy WinPE 1 lần | Manual (VM) | Pending VM |

---

### D. Màn Hình 3: Kho Tải ISO & Dán Link (`IsoCatalog`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-18 | Lọc danh mục & tìm kiếm nhanh | Bấm từng chip danh mục (`Windows 11`, `LTSC`, `Siêu Nhẹ`...) và gõ từ khóa vào ô tìm kiếm | Danh sách lọc chính xác, không bị crash khi danh sách lọc rỗng | Auto + Manual | PASS |
| TC-19 | Kiểm tra link Mirror (`Probe`) | Chọn 1 ISO, chọn Mirror, bấm `📡 Kiểm Tra Link` | Hiển thị trạng thái khả dụng (HTTP 200 / dung lượng) màu xanh hoặc báo lỗi màu đỏ | Manual | Verified |
| TC-20 | Tải ISO 8 luồng & cô lập thanh tiến trình | Bấm `⚡ Tải ISO (8 Luồng IDM)` cho ISO A, sau đó bấm xem ISO B | Thanh progress bar + nút `⏹ Hủy Tải` **chỉ** hiện ở ISO A; danh sách trái gắn badge `⬇ xx%` trên ISO A; ISO B chỉ hiện dòng ghi chú gọn; thanh Global Download Bar dưới Top Bar cập nhật liên tục | Manual | Verified |
| TC-21 | Hủy tải ISO giữa chừng | Khi đang tải, bấm `⏹ Hủy Tải` (trong trang hoặc trên Global Download Bar) | Dừng tải ngay, giải phóng trạng thái `iso_dl_busy`, xóa thanh progress | Manual | Verified |
| TC-22 | Dán link ISO trực tiếp | Dán URL trực tiếp / Google Drive / `fido://`, bấm `⬇ Tải Link` | Thanh tiến trình hiện ngay tại khung dán link phía trên + trên Global Download Bar | Manual | Verified |
| TC-23 | Đổi thư mục lưu ISO | Bấm `📂 Đổi Thư Mục`, chọn thư mục khác | Cập nhật đường dẫn lưu, áp dụng cho lần tải tiếp theo | Manual | Verified |

---

### E. Màn Hình 4: Tối Ưu & Phần Mềm (`OptimizerSoftware`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-24 | Bật/tắt 19 tinh chỉnh tối ưu Windows | Tick/bỏ tick các tùy chọn tối ưu, bấm `💾 Lưu Tùy Chọn` | Lưu thành công vào `Config/optimizer_prefs.json`, giữ nguyên khi mở lại app | Auto + Manual | PASS |
| TC-25 | Xem trước & chạy Script Tối Ưu | Bấm `👁 Xem Script` / `⚡ Chạy Tối Ưu Ngay` | Xem đúng nội dung `AutoWin_Optimizer.ps1`; khi chạy stream log vào Console bên phải | Auto + Manual | PASS |
| TC-26 | Tìm kiếm & chọn Phần Mềm (44 ứng dụng) | Chuyển sang tab `📦 Phần Mềm`, lọc theo tên, tick chọn vài ứng dụng | Lọc chính xác, đếm đúng số lượng đã chọn | Auto + Manual | PASS |
| TC-27 | Cài đặt phần mềm / Tải Offline | Bấm `🚀 Cài Phần Mềm Đã Chọn` hoặc `⬇ Tải Offline` | Kích hoạt Global Download Bar dưới Top Bar + stream log PowerShell theo thời gian thực | Auto + Manual | PASS |

---

### F. Màn Hình 5: Cài & Sửa Lỗi Office (`OfficeToolkit`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-28 | Cấu hình bộ cài Office ODT | Chọn phiên bản (2024/2021/365), kiến trúc (64/32-bit), ngôn ngữ, Project/Visio, chỉ cài Core | Cập nhật lựa chọn chính xác | Manual | Verified |
| TC-29 | Tải & Cài Office từ MS CDN | Bấm `🚀 Tải & Cài Đặt Office Ngay (MS CDN)` | Kích hoạt Global Download Bar, tải ODT + chạy cài đặt, ghi log vào Console | Manual | Verified |
| TC-30 | Kiểm tra bản quyền Office | Bấm `🔍 Kiểm Tra Bản Quyền Office` | Trả về báo cáo trạng thái bản quyền & dấu vết crack/Ohook | Auto | PASS |
| TC-31 | Sửa lỗi nhanh (QuickRepair / Icon / Gỡ Crack) | Bấm từng nút bảo trì Office | Thực thi lệnh nền, hiển thị nhật ký trực tiếp | Manual | Verified |

---

### G. Màn Hình 6: Custom ISO Builder (`CustomIso`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-32 | Chọn ISO gốc & đọc danh sách Edition | Chọn file ISO Windows gốc | Hiển thị danh sách phiên bản bên trong `install.wim`/`install.esd` | Manual | Verified |
| TC-33 | Tùy chỉnh nhúng Driver / Unattend / Tối ưu / Phần mềm | Chọn thư mục Driver, bật các tùy chọn đóng gói, chọn đường dẫn ISO đầu ra | Giao diện không tràn, các nút `📂 Chọn` thẳng hàng | Manual | Verified |
| TC-34 | Đóng gói Custom ISO | Bấm `📦 Bắt Đầu Đóng Gói ISO` | Chạy DISM mount/inject/unmount và đóng gói trực tiếp file `.iso` Bootable BIOS+UEFI bằng bộ tạo ISO thuần Rust (`iso_writer.rs`), không cần `oscdimg.exe` | Auto + Manual | Verified |

---

### H. Màn Hình 7: Quét & Cài Driver (`DriverManager`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-35 | Quét thiết bị PnP | Bấm `🔍 Quét Phần Cứng & Driver` | Liệt kê đầy đủ thiết bị (166 thiết bị trên máy test), hiển thị badge Đủ / Thiếu Driver | Auto | PASS |
| TC-36 | Lọc thiết bị thiếu/lỗi Driver | Tick `⚠ Chỉ hiện thiết bị thiếu/lỗi Driver` | Chỉ hiển thị thiết bị có `problem_code != 0` hoặc `status != OK` | Manual | Verified |
| TC-37 | Tìm trên Microsoft Update Catalog | Nhập tên thiết bị / Hardware ID, bấm `🔍 Tìm Catalog` | Trả về danh sách kết quả (không bị dư khoảng trống), bấm `🌐 Catalog` mở trình duyệt | Manual | Verified |
| TC-38 | Backup / Nạp Driver INF / Windows Update WHQL | Chọn thư mục sao lưu/INF và bấm chạy | Chạy `dism /Export-Driver` hoặc `pnputil /add-driver`, ghi log trực tiếp | Manual | Verified |

---

### I. Màn Hình 8: Ổ Cứng · RAM & Dọn Rác (`HardwareHealth`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-39 | Theo dõi RAM Win32 Native & Giải phóng RAM | Xem thanh RAM, bấm `🔄 Cập nhật`, bấm `⚡ Giải Phóng RAM` | Hiển thị đúng `GB đang dùng / Tổng GB (%)`, giải phóng Standby List không treo máy | Auto + Manual | PASS |
| TC-40 | Test RAM nhanh | Chọn dung lượng test (32/256/512 MB), bấm `🧪 Test RAM Nhanh` | Cấp phát, ghi/kiểm tra pattern byte và giải phóng sạch, báo `PASS` | Auto | PASS |
| TC-41 | Quét sức khỏe SMART ổ cứng & thanh RAM | Bấm `🔍 Quét Ổ Cứng & RAM` | Liệt kê model ổ cứng, nhiệt độ/tuổi thọ, thông tin từng khe RAM (`2` thanh trên máy test) | Auto | PASS |
| TC-42 | Quét & Dọn rác thông minh (7 nhóm) | Bấm `🔍 Quét Rác Hệ Thống`, kiểm tra 7 danh mục, bấm `🧹 Dọn Các Mục Đã Chọn` | Tính đúng dung lượng từng nhóm (Temp, WU Cache, Browser, WER, DeliveryOpt, DX Cache, Recycle Bin), đổi ngôn ngữ VI/EN chuẩn | Auto + Manual | PASS |

---

### J. Màn Hình 9: Sửa Lỗi Windows (`WindowsRepair`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-43 | Hiển thị 24 tác vụ & lọc nhanh | Mở trang, gõ từ khóa (VD: `mạng`, `network`, `360`, `sfc`) | Hiển thị 24 thẻ gọn gàng (không bị kéo giãn khoảng trống thừa), lọc được cả tiếng Việt lẫn tiếng Anh | Auto + Manual | PASS |
| TC-44 | Thực thi 1 tác vụ sửa lỗi (VD: Reset Mạng & DNS) | Bấm `▶ Chạy` trên `Reset Mạng & DNS` | Chạy `netsh winsock/ip reset` + `ipconfig /flushdns`, stream log trực tiếp vào Console bên phải, hiện popup hoàn tất | Manual | Verified |

---

### K. Màn Hình 10: Sao Lưu & Phục Hồi (`BackupRestore`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-45 | Hiển thị 8 thư mục người dùng | Mở trang Sao Lưu & Phục Hồi | Hiện 8 checkbox (Desktop, Documents, Downloads, Pictures, Videos, Music, Zalo, Bookmarks) + dung lượng; không dư khoảng trống | Auto + Manual | PASS |
| TC-46 | Sao lưu Robocopy 8 luồng (`/MT:8`) | Chọn thư mục nguồn + đích, bấm `💾 Bắt Đầu Sao Lưu Ngay` | Sao lưu thành công bằng Robocopy đa luồng, ghi log chi tiết | Auto | PASS |
| TC-47 | Phục hồi dữ liệu & Tạo System Restore Point | Chọn thư mục backup bấm Phục Hồi / nhập tên điểm khôi phục bấm Tạo | Thực thi an toàn, báo kết quả trong Console & Popup | Manual | Verified |

---

### L. Màn Hình 11: Chia Ổ & Phân Vùng (`PartitionManager`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-48 | Quét danh sách phân vùng | Bấm `🔄 Quét Phân Vùng` | Liệt kê đúng các phân vùng hiện có (`C:`, `D:`, dung lượng trống/tổng, NTFS/FAT32) | Auto | PASS |
| TC-49 | Tách ổ / Mở rộng / Xóa phân vùng / Tắt Hibernation | Chọn ổ, nhập dung lượng GB muốn tách, thực thi | Chỉ thực thi khi có quyền Admin; bảo vệ không cho xóa nhầm ổ hệ thống `C:` | Manual (VM) | Pending VM |

---

### M. Màn Hình 12: Máy In & Share LAN (`PrinterToolkit`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-50 | Quét máy in đã cài & CSDL 41 Driver hãng | Mở trang, lọc theo hãng/từ khóa | Hiển thị danh sách máy in đang cài & 41 driver hãng gọn gàng (không dư khoảng trống), bấm `🌐 Tải Hãng` mở đúng trang tải | Auto + Manual | PASS |
| TC-51 | Sửa lỗi Share máy in LAN (`0x0000011b` / `0x00000709`) | Bấm nút fix lỗi Share LAN / Lưu thông tin đăng nhập LAN / Tạo Local Port | Mở đúng Dialog nhập credential hoặc UNC port, áp dụng cấu hình & ghi log | Manual | Verified |

---

### N. Màn Hình 13: Tạo USB Boot (`UsbBoot`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-52 | Quét ổ USB Flash | Cắm/tháo USB, bấm `🔄 Quét USB` | Chỉ liệt kê ổ USB Removable (tuyệt đối không liệt kê ổ cứng nội bộ chứa Windows) | Auto | PASS |
| TC-53 | Tạo USB Boot Windows / Dual WinPE | Chọn USB, chọn ISO Windows (+ ISO WinPE), chọn FAT32/GPT hoặc NTFS, bấm Tạo | Xác nhận quyền Admin, format & chép bộ cài theo tiến trình | Manual (USB) | Pending USB |

---

### O. Màn Hình 14: Gỡ Crack & Bản Quyền (`LicenseClean`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-54 | Kiểm tra bản quyền Windows & dấu vết KMS | Bấm `🔍 Kiểm Tra Bản Quyền` | Hiển thị tên phiên bản Windows, trạng thái kích hoạt (`Licensed`), OEM key (nếu có), cảnh báo dấu vết KMS/crack | Auto | PASS |
| TC-55 | Dọn KMS / Kích hoạt OEM Key | Bấm nút dọn KMS hoặc nhập key OEM kích hoạt | Thực thi an toàn khi có Admin, ghi log chi tiết | Manual (VM) | Pending VM |

---

### P. Màn Hình 15: Tắt BitLocker (`BitLocker`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-56 | Quét trạng thái BitLocker các ổ | Bấm `🔄 Quét Trạng Thái BitLocker` | Liệt kê tất cả phân vùng (`C:`, `D:`...), phần trăm mã hóa, trạng thái Khóa/Mở/Tắt | Auto | PASS |
| TC-57 | Giải mã / Tạm dừng / Xuất Recovery Key | Bấm các nút thao tác trên ổ đang bật BitLocker | Gọi `manage-bde` đúng tham số, ghi log và cập nhật lại badge BitLocker trên Top Bar | Manual | Verified |

---

### Q. Màn Hình 16: Cài Đặt (`Settings`)

| Mã TC | Chức năng | Các bước thực hiện | Kết quả mong đợi | Loại | Trạng thái |
|---|---|---|---|---|---|
| TC-58 | Đổi giao diện Sáng/Tối & Ngôn ngữ VI/EN | Chọn trực tiếp trong trang Cài Đặt | Cập nhật tức thì toàn app và lưu vào `Config/ui_prefs.json` | Auto + Manual | PASS |
| TC-59 | Bật/tắt Dry-Run & đổi thư mục tải ISO mặc định | Bật/tắt checkbox Dry-Run, chọn thư mục ISO, bấm `📂 Mở Thư Mục Ứng Dụng` | Lưu đúng cấu hình, mở Explorer đúng thư mục chứa `.exe` | Manual | Verified |
| TC-60 | Tóm tắt hệ thống & quyền hạn | Kiểm tra thẻ cuối trang Cài Đặt | Hiển thị đúng 4 badge (`UEFI·GPT·RAM`, `TPM`, `BitLocker`, `Storage`) theo đúng ngôn ngữ VI/EN đang chọn | Auto + Manual | PASS |

---

## 3. Hướng Dẫn Chạy Lại Bộ Kiểm Thử Tự Động

Mở PowerShell tại thư mục `AllTechnician-Rust` và chạy:

```powershell
cargo test -- --nocapture --test-threads=1
```

> Tất cả 17 bài test tự động đều chạy ở chế độ **chỉ đọc (read-only)** hoặc **Dry-Run trong thư mục tạm**, hoàn toàn an toàn và không làm thay đổi dữ liệu hay cấu hình Windows.
