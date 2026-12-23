// AllTechnician v1.0.0 — Interactive Website Logic (Bilingual VI/EN + Dark/Light + 16-Screen Explorer)

const I18N = {
  vi: {
    nav_highlights: "Nổi bật",
    nav_features: "16 Chức năng",
    nav_guides: "Hướng dẫn",
    nav_arch: "Công nghệ",
    nav_safety: "An toàn",
    nav_download: "Tải xuống",
    nav_cta: "Tải .exe",
    hero_eyebrow: "Rust Native · 1 File .exe Độc Lập · 12.04 MB",
    hero_title: "Bộ Công Cụ Kỹ Thuật Viên Windows Toàn Diện",
    hero_sub: "Hợp nhất trọn bộ 16 màn hình cài đặt, tối ưu, sao lưu, sửa lỗi và cứu hộ Windows trong một tệp thực thi duy nhất. Không cần .NET Runtime, khởi động tức thì trên PC, Máy Ảo (VM) và Windows ARM64.",
    hero_dl: "Tải AllTechnician.exe (v1.0.0)",
    hero_github: "Xem Mã Nguồn GitHub",
    stat_size: "1 file .exe độc lập",
    stat_screens: "Màn hình chức năng",
    stat_catalog: "ISO · Phần mềm · Sửa lỗi",
    stat_scan: "Quét phần cứng Win32",
    mock_search: "Tìm chức năng...",
    mock_overview: "Tổng Quan",
    group_deploy: "CÀI ĐẶT & TRIỂN KHAI",
    group_hw: "PHẦN CỨNG & Ổ ĐĨA",
    group_repair: "SỬA LỖI & BẢO TRÌ",
    hl_title: "Tại Sao Chọn AllTechnician?",
    hl_sub: "Được xây dựng lại từ đầu bằng Rust Native nhằm đạt tốc độ tức thì, độ ổn định cao và trải nghiệm tối giản cho kỹ thuật viên.",
    hl1_t: "Độc Lập 1 File .exe (~12 MB)",
    hl1_d: "Không cần cài .NET 8 Runtime hay WebView2. Chép vào USB là chạy ngay trên mọi máy Windows 10/11 từ cấu hình yếu đến máy trạm.",
    hl2_t: "Chạy Mượt Trên Máy Ảo & ARM64",
    hl2_d: "Tự nhận diện VMware, VirtualBox, Hyper-V, Parallels, QEMU & Windows ARM64 với 3 tầng fallback đồ họa (Glow ↔ DX12 → Software) và quét phần cứng < 5ms.",
    hl3_t: "An Toàn Tuyệt Đối, Chống Bấm Nhầm",
    hl3_d: "Mặc định bật DRY-RUN, có hộp thoại cảnh báo khi bật REAL MODE và trước mọi tác vụ can thiệp ổ đĩa, phân vùng, USB, BitLocker và KMS.",
    hl4_t: "Tải ISO 8 Luồng & Thanh Tiến Trình Toàn Cục",
    hl4_d: "Hỗ trợ Microsoft CDN (Fido), Internet Archive, Google Drive & dán link trực tiếp. Thanh tiến trình cố định dưới Top Bar giúp theo dõi liên tục ở mọi trang.",
    hl5_t: "Đóng Gói Custom ISO Không Cần ADK",
    hl5_d: "Tích hợp sẵn bộ ghi ISO 9660 Level 3 (>4 GB) + Joliet + El Torito Dual-Boot BIOS/UEFI viết thuần Rust, không phụ thuộc oscdimg.exe.",
    hl6_t: "100% Song Ngữ & Sáng / Tối Tức Thì",
    hl6_d: "Chuyển đổi tức thì Tiếng Việt / English (bao gồm toàn bộ 19 ISO, 44 phần mềm, 24 tác vụ sửa lỗi) cùng giao diện Graphite Dark & Alabaster Light.",
    feat_title: "Khám Phá Trọn Bộ 16 Màn Hình Chức Năng",
    feat_sub: "Lọc theo nhóm nghiệp vụ hoặc tìm nhanh công cụ — bấm vào bất kỳ thẻ nào để xem chi tiết đầy đủ tính năng.",
    tab_all: "Tất cả (16)",
    tab_deploy: "Cài Đặt & Triển Khai (6)",
    tab_hw: "Phần Cứng & Ổ Đĩa (5)",
    tab_repair: "Sửa Lỗi & Bảo Trì (5)",
    search_ph: "Tìm chức năng (VD: BitLocker, ISO, Driver, USB...)",
    guide_title: "Hướng Dẫn Sử Dụng Chi Tiết Từng Chức Năng (16/16)",
    guide_sub: "Chọn bất kỳ chức năng nào bên dưới để xem mô phỏng trực quan từng bước kèm chế độ tự phát giống video hướng dẫn.",
    guide_play: "▶ Phát hướng dẫn",
    guide_pause: "⏸ Tạm dừng",
    modal_guide_btn: "Xem hướng dẫn trực quan →",
    arch_title: "Kiến Trúc & Công Nghệ Lõi",
    tech_rust: "An toàn bộ nhớ không Garbage Collector, đóng gói 1 binary x64 ~12.04 MB.",
    tech_egui: "Immediate-Mode GUI mượt 180ms transition, 3 tầng fallback Glow / DX12 / Software.",
    tech_tokio: "Tải HTTP Range 8 luồng (rustls), chạy nền DISM / Robocopy / PowerShell.",
    tech_win32: "GlobalMemoryStatusEx, EmptyWorkingSet, GetFirmwareType, IOCTL ổ đĩa & UAC.",
    safe_badge: "ĐÃ KIỂM THỬ TỰ ĐỘNG",
    safe_title: "19 Bài Test Tự Động & 60 Kịch Bản Kiểm Thử",
    safe_desc: "Mọi thay đổi đều được xác minh bằng bộ test tự động chạy an toàn ở chế độ read-only / Dry-Run (cargo test), bao phủ quét phần cứng, sinh autounattend.xml 3 nhánh Windows, Robocopy, 24 tác vụ sửa lỗi song ngữ và đóng gói ISO 9660/El Torito thuần Rust.",
    safe_1: "Mặc định bật DRY-RUN, xuất sẵn script kiểm tra vào DryRun_Staging",
    safe_2: "Popup cảnh báo đỏ trước khi bật REAL MODE & các lệnh xóa/format",
    safe_3: "Khóa bảo vệ ổ hệ thống C: (>= 35 GB) và chỉ hiện USB Removable",
    safe_4: "Dữ liệu JSON tự loại bỏ UTF-8 BOM, dễ dàng tùy biến ngoài không cần build lại",
    dl_title: "Sẵn Sàng Trải Nghiệm AllTechnician v1.0.0?",
    dl_sub: "Tải ngay tệp thực thi độc lập cho Windows 10 / 11 (x64 · tương thích Máy Ảo & ARM64) — hoàn toàn miễn phí theo giấy phép MIT.",
    dl_btn_exe: "Tải AllTechnician.exe (12.04 MB)",
    dl_btn_rel: "Trang GitHub Release v1.0.0",
    footer_copy: "MIT License — Copyright © 2026 Tuấn Minh",
    theme_light: "Sáng",
    theme_dark: "Tối",
  },
  en: {
    nav_highlights: "Highlights",
    nav_features: "16 Features",
    nav_guides: "Guides",
    nav_arch: "Tech Stack",
    nav_safety: "Safety",
    nav_download: "Download",
    nav_cta: "Download .exe",
    hero_eyebrow: "Rust Native · Single Standalone .exe · 12.04 MB",
    hero_title: "All-in-One Windows Technician Toolkit",
    hero_sub: "Unifies 16 Windows deployment, optimization, backup, repair, and rescue screens into one portable native binary. Zero .NET Runtime required — instant startup on PCs, Virtual Machines (VM), and Windows ARM64.",
    hero_dl: "Download AllTechnician.exe (v1.0.0)",
    hero_github: "View Source on GitHub",
    stat_size: "Single portable .exe",
    stat_screens: "Full-featured screens",
    stat_catalog: "ISOs · Apps · Repairs",
    stat_scan: "Win32 hardware scan",
    mock_search: "Search tools...",
    mock_overview: "Overview",
    group_deploy: "DEPLOYMENT & SETUP",
    group_hw: "HARDWARE & DISK",
    group_repair: "REPAIR & SUPPORT",
    hl_title: "Why AllTechnician?",
    hl_sub: "Engineered from the ground up in Native Rust for instant responsiveness, rock-solid reliability, and a calm minimalist workflow.",
    hl1_t: "Single Standalone .exe (~12 MB)",
    hl1_d: "Zero .NET 8 Runtime or WebView2 dependencies. Drop onto any USB stick and run immediately on Windows 10/11 from low-end laptops to workstations.",
    hl2_t: "VM & Windows ARM64 Ready",
    hl2_d: "Auto-detects VMware, VirtualBox, Hyper-V, Parallels, QEMU & ARM64 with a 3-tier graphics fallback (Glow ↔ DX12 → Software) and < 5 ms Win32 hardware scan.",
    hl3_t: "Safety-First Guardrails",
    hl3_d: "Starts in DRY-RUN by default with bilingual confirmation popups before enabling REAL MODE or executing destructive disk, USB, BitLocker, and KMS actions.",
    hl4_t: "8-Thread ISO Downloader & Global Bar",
    hl4_d: "Supports Microsoft CDN (Fido), Internet Archive, Google Drive & direct URLs. A persistent Global Download Bar tracks progress across every screen.",
    hl5_t: "Pure-Rust Bootable ISO Builder",
    hl5_d: "Built-in ISO 9660 Level 3 (>4 GB) + Joliet + El Torito Dual-Boot (BIOS & UEFI) writer in pure Rust — zero dependency on oscdimg.exe or Windows ADK.",
    hl6_t: "100% Bilingual & Dark / Light Mode",
    hl6_d: "Instant Vietnamese / English switching (including all 19 ISOs, 44 apps, 24 repair tasks) paired with Graphite Dark & Alabaster Light themes.",
    feat_title: "Explore All 16 Functional Screens",
    feat_sub: "Filter by workflow group or search instantly — click any card to inspect full technical capabilities.",
    tab_all: "All (16)",
    tab_deploy: "Deployment (6)",
    tab_hw: "Hardware & Disk (5)",
    tab_repair: "Repair & Support (5)",
    search_ph: "Search features (e.g. BitLocker, ISO, Driver, USB...)",
    guide_title: "Interactive Step-by-Step Guides (All 16 Features)",
    guide_sub: "Select any feature below to view its interactive visual walkthrough and auto-play step demo.",
    guide_play: "▶ Auto-Play Demo",
    guide_pause: "⏸ Pause Demo",
    modal_guide_btn: "Open Visual Guide →",
    arch_title: "Architecture & Core Tech Stack",
    tech_rust: "Memory-safe native performance without GC in a single ~12.04 MB x64 binary.",
    tech_egui: "Immediate-Mode GUI with 180 ms transitions and 3-tier Glow / DX12 / Software fallback.",
    tech_tokio: "8-thread HTTP Range downloader (rustls) & async DISM / Robocopy / PowerShell execution.",
    tech_win32: "Direct GlobalMemoryStatusEx, EmptyWorkingSet, GetFirmwareType, Disk IOCTL & UAC.",
    safe_badge: "AUTOMATED VERIFICATION",
    safe_title: "19 Automated Tests & 60 Test Cases",
    safe_desc: "Verified with a safe read-only / Dry-Run automated test suite (cargo test) covering hardware scanning, 3-branch autounattend.xml generation, Robocopy, 24 bilingual repair tasks, and Pure-Rust ISO 9660/El Torito packaging.",
    safe_1: "DRY-RUN enabled by default, writing inspectable scripts to DryRun_Staging",
    safe_2: "Red confirmation modals before enabling REAL MODE or formatting disks/USBs",
    safe_3: "Protects system drive C: (>= 35 GB floor) and restricts USB targets to Removable drives",
    safe_4: "BOM-safe external JSON catalogs editable without recompiling the binary",
    dl_title: "Ready to Try AllTechnician v1.0.0?",
    dl_sub: "Download the standalone executable for Windows 10 / 11 (x64 · PC, VM & ARM64 compatible) — free and open-source under MIT License.",
    dl_btn_exe: "Download AllTechnician.exe (12.04 MB)",
    dl_btn_rel: "GitHub Release v1.0.0",
    footer_copy: "MIT License — Copyright © 2026 Tuấn Minh",
    theme_light: "Light",
    theme_dark: "Dark",
  },
};

const FEATURES = [
  {
    cat: "deploy", code: "HOME", color: "blue",
    vi: { title: "Tổng Quan & Cấu Hình", desc: "Trung tâm điều khiển với 4 thẻ KPI phần cứng, chuyển nhóm 14 công cụ và thanh dung lượng ổ đĩa.", bullets: ["Quét tức thì < 5ms bằng Win32 API (OS, CPU, RAM, UEFI/GPT, Ổ đĩa)", "Theo dõi trực tiếp TPM 2.0, BitLocker và Driver ổ cứng (NVMe/VMD)", "Thanh chuyển nhóm nhanh (Tất cả / Cài Đặt / Phần Cứng / Sửa Lỗi)"] },
    en: { title: "Dashboard & Overview", desc: "Command center with 4 hardware KPI cards, categorized quick-launch tabs, and live drive storage bars.", bullets: ["Instant < 5ms Win32 telemetry (OS, CPU, RAM, UEFI/GPT, Drives)", "Live TPM 2.0, BitLocker, and Storage Driver (NVMe/VMD) status", "One-click category tabs (All / Deployment / Hardware / Repair)"] },
  },
  {
    cat: "deploy", code: "OS", color: "blue",
    vi: { title: "Cài Win 1-Click (BFOS)", desc: "Cài lại Windows trực tiếp từ ổ cứng qua WinPE không cần USB, tự sinh autounattend.xml & Bypass TPM 2.0.", bullets: ["Đọc nhanh danh sách phiên bản trong file ISO / WIM / ESD", "Sinh autounattend.xml chuẩn cho 3 nhánh Windows 7 / 8.1 / 10-11", "Tích hợp chế độ DRY-RUN an toàn và popup cảnh báo REAL MODE"] },
    en: { title: "1-Click Reinstall (BFOS)", desc: "Deploy Windows directly from local disk via WinPE without a USB, with autounattend.xml & TPM 2.0 bypass.", bullets: ["Inspects Windows editions inside ISO / WIM / ESD images", "Generates branch-specific autounattend.xml for Win 7, 8.1 & 10/11", "Safe DRY-RUN simulation mode plus REAL MODE confirmation guard"] },
  },
  {
    cat: "deploy", code: "ISO", color: "blue",
    vi: { title: "Kho ISO & Dán Link (19 Bản)", desc: "Tải 8 luồng tốc độ cao từ Microsoft CDN (Fido), Internet Archive (Tiny10/11, LTSC, Win 7–11) & dán link.", bullets: ["19 bộ cài Windows song ngữ VI/EN kèm kiểm tra link mirror (Probe)", "Cô lập thanh tiến trình theo đúng bản ISO đang tải + badge % trên danh sách", "Đồng bộ trực tiếp với thanh theo dõi tiến trình tải toàn cục dưới Top Bar"] },
    en: { title: "ISO Catalog & Links (19 ISOs)", desc: "8-thread downloader for Microsoft CDN (Fido), Internet Archive (Tiny10/11, LTSC, Win 7–11) & direct URLs.", bullets: ["19 bilingual Windows ISOs with built-in mirror reachability probing", "Per-ISO isolated progress bar + live % badge on active download", "Synced continuously with the Global Download Bar below the Top Bar"] },
  },
  {
    cat: "deploy", code: "OPT", color: "blue",
    vi: { title: "Tối Ưu & 44 Phần Mềm", desc: "19 tinh chỉnh mượt máy, tắt quảng cáo/Copilot và cài tự động hoặc tải offline 44 ứng dụng phổ biến.", bullets: ["Lưu tùy chọn vào Config/optimizer_prefs.json và xem trước script .ps1", "44 phần mềm (Trình duyệt, Bộ gõ, Office, PDF, Media, Dev) song ngữ VI/EN", "Hỗ trợ cài qua Winget / Direct URL / Portable ZIP và tải bộ cài Offline"] },
    en: { title: "Optimizer & 44 Softwares", desc: "19 Windows performance/privacy tweaks plus silent batch installer & offline downloader for 44 apps.", bullets: ["Saves preferences to Config/optimizer_prefs.json with .ps1 preview", "44 bilingual apps across Browsers, IME, Office, PDF, Media & Dev tools", "Supports Winget, Direct URLs, Portable ZIPs & Offline Download mode"] },
  },
  {
    cat: "deploy", code: "O365", color: "blue",
    vi: { title: "Cài & Sửa Lỗi Office (ODT)", desc: "Tải & cài đặt Office 2019/2021/2024/365 chính chủ Microsoft CDN kèm Project/Visio, QuickRepair & kiểm tra bản quyền.", bullets: ["Sinh configuration.xml ODT chính chủ, hỗ trợ chỉ cài Word/Excel/PowerPoint", "Kiểm tra trạng thái bản quyền & phát hiện dấu vết Crack/Ohook", "QuickRepair, sửa lỗi icon trắng và gỡ sạch bản Office cũ"] },
    en: { title: "Office Toolkit (ODT)", desc: "Install official Microsoft Office 2019/2021/2024/365 from MS CDN with Project/Visio, QuickRepair & license check.", bullets: ["Generates official ODT configuration.xml with Core-only option", "Inspects Office activation status and detects KMS/Ohook traces", "Built-in QuickRepair, icon repair & clean uninstall helpers"] },
  },
  {
    cat: "deploy", code: "PKG", color: "blue",
    vi: { title: "Custom ISO Builder", desc: "Xuất phiên bản Windows, nhúng Driver INF, autounattend.xml & đóng gói ISO Bootable bằng bộ tạo ISO thuần Rust.", bullets: ["DISM Export-Image /Compress:max, Mount-Wim và bơm thư mục Driver INF", "Đóng gói ISO 9660 Level 3 (>4 GB) + Joliet + El Torito BIOS/UEFI thuần Rust", "Hoạt động độc lập hoàn toàn không cần Windows ADK hay oscdimg.exe"] },
    en: { title: "Custom ISO Builder", desc: "Export Windows edition, inject INF drivers & scripts, then package bootable ISO via Pure-Rust ISO Writer.", bullets: ["DISM Export-Image /Compress:max, Mount-Wim & recursive INF driver injection", "Pure-Rust ISO 9660 Level 3 (>4 GB) + Joliet + El Torito Dual-Boot writer", "Zero external dependency on Windows ADK or oscdimg.exe"] },
  },
  {
    cat: "hardware", code: "DRV", color: "green",
    vi: { title: "Quét & Cài Driver", desc: "Quét thiết bị PnP thiếu/lỗi driver, cài WHQL qua Windows Update, Backup/Restore INF & tra cứu Microsoft Catalog.", bullets: ["Quét toàn bộ thiết bị PnP và lọc nhanh thiết bị có dấu chấm than lỗi", "Sao lưu driver bên thứ 3 bằng DISM & nạp lại hàng loạt bằng PnPUtil", "Tìm kiếm trực tiếp trên Microsoft Update Catalog ngay trong ứng dụng"] },
    en: { title: "Driver Manager", desc: "Scan missing/error PnP drivers, install WHQL updates, backup/restore INF & query MS Update Catalog.", bullets: ["Lists all PnP devices with one-click missing/error filter", "Exports third-party drivers via DISM & restores via PnPUtil", "Built-in Microsoft Update Catalog search with direct links"] },
  },
  {
    cat: "hardware", code: "RAM", color: "green",
    vi: { title: "Ổ Cứng · RAM & Dọn Rác", desc: "Quét SMART ổ đĩa, xả Standby RAM bằng Win32 Native, Test RAM 4-pattern & dọn rác thông minh 7 danh mục.", bullets: ["Theo dõi & giải phóng RAM tức thì bằng Win32 API (không cần app ngoài)", "Test lỗi RAM 4-pattern (0x55/0xAA/0xFF/0x00) an toàn bằng bộ nhớ native", "Quét & dọn 7 nhóm rác (Temp, WU Cache, Browser, WER, Shader, Recycle Bin)"] },
    en: { title: "Disk · RAM & Cleanup", desc: "Disk S.M.A.R.T health, native Win32 Standby RAM purge, 4-pattern RAM test & 7-category smart cleanup.", bullets: ["Real-time RAM monitor & instant Standby List purge via Win32 API", "Native 4-pattern RAM integrity test (0x55/0xAA/0xFF/0x00)", "Scans & cleans 7 safe junk categories with weekly auto-cleanup option"] },
  },
  {
    cat: "hardware", code: "DSK", color: "green",
    vi: { title: "Chia Ổ & Phân Vùng", desc: "Tách ổ C: an toàn (giữ sàn 35 GB), mở rộng gộp vùng trống, xóa phân vùng dữ liệu & tắt Hibernation.", bullets: ["Hiển thị dung lượng trống, mức có thể thu nhỏ & mở rộng từng phân vùng", "Khóa an toàn bảo vệ ổ hệ thống C: và yêu cầu xác nhận trước khi tách/xóa", "Tắt nhanh Hibernation để thu hồi hàng GB dung lượng trống"] },
    en: { title: "Partition Manager", desc: "Safely split C: (35 GB floor), extend into unallocated space, delete data volumes & disable Hibernation.", bullets: ["Displays free/total space, max shrinkable & max extendable GB", "Protects system drive C: with confirmation modals before split/delete", "One-click Hibernation disable to reclaim gigabytes of disk space"] },
  },
  {
    cat: "hardware", code: "USB", color: "green",
    vi: { title: "Tạo USB Boot & WinPE", desc: "Tạo USB cài Win GPT/FAT32 (tự cắt install.wim > 4 GB) & USB WinPE cứu hộ 2 phân vùng ẩn 0x1C chống virus.", bullets: ["Chỉ liệt kê ổ USB Removable — tuyệt đối không hiện nhầm ổ cứng nội bộ", "Tự động cắt install.wim > 4 GB thành install.swm khi tạo chuẩn GPT/FAT32", "Hỗ trợ tạo USB WinPE 2 phân vùng và bật/tắt ẩn phân vùng Boot 0x1C"] },
    en: { title: "USB Boot Creator", desc: "Build GPT/FAT32 Windows USBs (auto-splitting WIM > 4 GB) & dual-partition hidden 0x1C WinPE rescue USBs.", bullets: ["Strictly filters for Removable USB disks (never lists internal OS drives)", "Automatically splits >4 GB install.wim into install.swm on FAT32", "Supports dual-partition WinPE USBs & toggling hidden 0x1C boot partition"] },
  },
  {
    cat: "hardware", code: "BIT", color: "green",
    vi: { title: "Quản Lý BitLocker", desc: "Kiểm tra trạng thái mã hóa, Bật mã hóa BitLocker (tự sinh Recovery Password 48 số), Tắt/Giải mã & Xuất Key.", bullets: ["Hỗ trợ cả 2 chiều: Bật mã hóa BitLocker & Tắt/Giải mã an toàn", "Tự động sinh & hiển thị Recovery Password 48 số trong Nhật Ký", "Xuất Recovery Key ra file .txt chỉ với 1 bấm nút"] },
    en: { title: "BitLocker Manager", desc: "Inspect encryption status, Enable BitLocker (auto 48-digit Recovery Password), Decrypt/Disable & Export Key.", bullets: ["Full two-way control: Enable encryption & Decrypt/Disable volumes", "Auto-generates and logs a 48-digit Recovery Password on enable", "One-click Recovery Key export to .txt file"] },
  },
  {
    cat: "repair", code: "FIX", color: "amber",
    vi: { title: "Sửa Lỗi Windows (24 Tác Vụ)", desc: "24 công cụ sửa lỗi 1-Click song ngữ: mạng/DNS, Firewall, Store, âm thanh, USB Token, SFC/DISM & gỡ bloatware.", bullets: ["Lọc nhanh theo từ khóa tiếng Việt hoặc tiếng Anh", "Gỡ sạch 360 Total Security / WPS / Opera, khóa IFEO & xóa Windows.old", "Mọi tác vụ đều có popup xác nhận & ghi nhật ký thời gian thực"] },
    en: { title: "Windows Repair (24 Tasks)", desc: "24 bilingual 1-click fixes: network/DNS, Firewall, Store, audio, USB Token TLS 1.2, SFC/DISM & bloatware removal.", bullets: ["Instant search across both Vietnamese and English task names", "Deep-removes 360/WPS/Opera, blocks bloatware via IFEO & deletes Windows.old", "Protected by confirmation prompts with live Console Log streaming"] },
  },
  {
    cat: "repair", code: "BKP", color: "amber",
    vi: { title: "Sao Lưu & Phục Hồi", desc: "Sao lưu siêu tốc 8 thư mục người dùng + Bookmarks Chrome/Edge bằng Robocopy 8 luồng (/MT:8) & Restore Point.", bullets: ["Desktop, Documents, Downloads, Pictures, Videos, Music, Zalo & Bookmarks", "Tự tính dung lượng từng thư mục ở luồng nền, không làm chậm khởi động", "Phục hồi 1-Click về máy mới và tạo System Restore Point nhanh"] },
    en: { title: "Backup & Restore", desc: "Fast 8-thread Robocopy (/MT:8) backup & restore for 8 user folders + Chrome/Edge Bookmarks & Restore Points.", bullets: ["Covers Desktop, Documents, Downloads, Pictures, Videos, Music, Zalo & Bookmarks", "Calculates folder sizes asynchronously in the background", "One-click restore to target PC plus System Restore Point creation"] },
  },
  {
    cat: "repair", code: "PRT", color: "amber",
    vi: { title: "Máy In & Share LAN", desc: "Fix 6 bước lỗi 0x0000011b / 0x00000709 / 0x00000bcb, sửa Canon LBP 2900/3000 CAPT & kho 41 hãng driver máy in.", bullets: ["Quét máy in đang cài, khởi động lại Spooler & tạo Local Port UNC", "Lưu thông tin đăng nhập máy in LAN qua hộp thoại chuyên dụng", "Kho 41 liên kết tải driver máy in chính hãng (Canon, HP, Brother, Epson...)"] },
    en: { title: "Printer & LAN Share", desc: "6-step fix for 0x0000011b / 0x00000709 / 0x00000bcb, Canon LBP 2900/3000 CAPT & 41 vendor driver links.", bullets: ["Lists installed printers, resets Print Spooler & creates Local UNC Ports", "Dedicated modal dialog for saving LAN printer credentials", "Curated database of 41 official printer driver download pages"] },
  },
  {
    cat: "repair", code: "KEY", color: "amber",
    vi: { title: "Gỡ Crack & Bản Quyền", desc: "Đọc Key OEM lưu trong BIOS Mainboard, kiểm tra trạng thái bản quyền Windows & gỡ sạch KMS / Crack / Ohook.", bullets: ["Kiểm tra chi tiết trạng thái kích hoạt slmgr & phát hiện dấu vết KMS", "Đọc và kích hoạt lại Key OEM chính hãng gắn trong BIOS", "Gỡ sạch dịch vụ KMS, tác vụ ẩn & dấu vết Ohook trên Windows/Office"] },
    en: { title: "License & KMS Clean", desc: "Read BIOS OEM product keys, inspect Windows activation status & deep-clean KMS / Crack / Ohook traces.", bullets: ["Inspects detailed slmgr activation state & flags KMS traces", "Reads embedded motherboard OEM key with one-click activation", "Deep-cleans rogue KMS services, tasks & Ohook traces"] },
  },
  {
    cat: "repair", code: "CFG", color: "amber",
    vi: { title: "Cài Đặt & Giới Thiệu (About)", desc: "Chuyển đổi Sáng/Tối, Tiếng Việt/English, DRY-RUN/REAL MODE, thư mục lưu ISO & thông tin tác giả MIT License.", bullets: ["Lưu cấu hình bền vững vào Config/ui_prefs.json", "Tóm tắt trạng thái phần cứng & quyền Administrator hiện tại", "Thẻ Giới Thiệu (About) với liên kết GitHub, Copy Hotline & Gửi Email"] },
    en: { title: "Settings & About", desc: "Configure Dark/Light theme, VI/EN language, DRY-RUN/REAL MODE, default ISO folder & MIT License info.", bullets: ["Persists all preferences automatically to Config/ui_prefs.json", "Displays live hardware summary & Administrator privilege status", "Dedicated About card with GitHub, Copy Hotline & Email actions"] },
  },
];

let currentLang = localStorage.getItem("alltech_lang") || "vi";
let currentTheme = localStorage.getItem("alltech_theme") || "dark";
let currentCat = "all";
let currentQuery = "";
let activeModalIdx = 0;
let activeGuideIdx = 0;
let activeGuideStep = 0;
let guideTimer = null;

// Dữ liệu hướng dẫn từng bước + mô phỏng màn hình & log trực quan cho cả 16 chức năng
const GUIDES = [
  {
    ui: { vi: ["Kiểm tra 4 thẻ KPI (Boot, RAM, TPM, BitLocker)", "Bấm 'Quét lại' để cập nhật phần cứng tức thì", "Chọn tab nhóm (Cài Đặt / Phần Cứng / Sửa Lỗi)", "Bấm thẻ công cụ hoặc kiểm tra thanh dung lượng ổ đĩa"], en: ["Check 4 KPI tiles (Boot, RAM, TPM, BitLocker)", "Click 'Rescan' to refresh hardware telemetry", "Switch category tabs (Deployment / Hardware / Repair)", "Click any tool card or inspect drive capacity bars"] },
    logs: ["[Win32] OS: Windows 11 Pro · UEFI / GPT", "[Win32] RAM: 15.6 GB · TPM 2.0 Ready", "[Scan] BitLocker: Off · Storage: Intel RST/VMD", "[OK] Dashboard ready in < 5 ms"],
    tip: { vi: "Mẹo: Mọi chỉ số trên Top Bar tự cập nhật ở nền, giúp bạn biết ngay máy có bị khóa BitLocker hay thiếu TPM 2.0 trước khi cài Win.", en: "Tip: Top Bar telemetry updates asynchronously so you immediately spot BitLocker locks or missing TPM 2.0 before reinstalling." },
  },
  {
    ui: { vi: ["Bấm 'Chọn File' nạp file .ISO / .WIM / .ESD", "Chọn phiên bản Windows (Pro/Home/LTSC) & Bypass TPM", "Kiểm tra 'Xem trước autounattend.xml' & giữ DRY-RUN", "Bấm 'Chạy Mô Phỏng DRY-RUN' (hoặc bật REAL MODE khi cài thật)"], en: ["Click 'Browse' to load .ISO / .WIM / .ESD", "Pick Windows Edition (Pro/Home/LTSC) & TPM Bypass", "Preview 'autounattend.xml' while in safe DRY-RUN", "Click 'Run Safe DRY-RUN' (or confirm REAL MODE to install)"] },
    logs: ["[DISM] Detected 6 Windows editions in install.wim", "[XML] Generated autounattend.xml (BypassTPM + LocalUser)", "[BFOS] Prepared DryRun_Staging/Session_2026", "[OK] Ready for WinPE 1-Click deployment"],
    tip: { vi: "An toàn: Luôn chạy thử ở chế độ DRY-RUN trước để kiểm tra script; khi chuyển sang REAL MODE, app sẽ hiện popup xác nhận đỏ.", en: "Safety: Test in DRY-RUN first to inspect generated scripts; switching to REAL MODE always prompts a red confirmation modal." },
  },
  {
    ui: { vi: ["Chọn chip danh mục (Windows 11, LTSC, Tiny10/11...) hoặc dán URL", "Chọn máy chủ Mirror & bấm 'Kiểm Tra Link (Probe)'", "Bấm 'Tải ISO (8 Luồng IDM)' để tải tốc độ cao", "Theo dõi % liên tục trên thanh Global Download Bar dưới Top Bar"], en: ["Filter by category chip (Win 11, LTSC, Tiny...) or paste URL", "Pick a Mirror and click 'Probe Mirror'", "Click 'Download ISO (8 Threads)' for max speed", "Monitor live % on the persistent Global Download Bar"] },
    logs: ["[Probe] HTTP 200 OK · Content-Length: 4.79 GB", "[DL] Spawning 8 parallel HTTP Range streams...", "[DL] 64.2% · 48.5 MB/s · ETA 00:36", "[OK] Saved ISO & pre-filled 1-Click Reinstall"],
    tip: { vi: "Mẹo: Bạn có thể chuyển sang màn hình khác trong lúc tải — thanh tiến trình toàn cục dưới Top Bar vẫn hiển thị và cho phép bấm Hủy bất kỳ lúc nào.", en: "Tip: Feel free to switch to any other screen while downloading — the Global Download Bar stays visible with live speed and Cancel." },
  },
  {
    ui: { vi: ["Tab Tối Ưu: Tick chọn 19 tinh chỉnh mượt máy & tắt quảng cáo", "Bấm 'Xem Script .ps1' hoặc 'Áp Dụng Tối Ưu Ngay'", "Chuyển sang Tab Phần Mềm: tìm & tick chọn trong 44 ứng dụng", "Bấm 'Cài Phần Mềm Đã Chọn' hoặc 'Tải Offline' về USB"], en: ["Optimizer Tab: Select from 19 Windows tweaks", "Click 'Preview .ps1' or 'Apply Selected Tweaks'", "Software Tab: Search & check from 44 bilingual apps", "Click 'Install Selected Apps' or 'Download Offline'"] },
    logs: ["[Opt] Applying 14 Registry & Privacy tweaks...", "[Sw] Installing Google Chrome, UniKey, WinRAR...", "[Sw] Progress tracked on Global Download Bar", "[OK] All selected tweaks & apps completed!"],
    tip: { vi: "Mẹo: Bấm 'Mặc Định Chuẩn' để chọn nhanh cấu hình tối ưu an toàn nhất cho máy văn phòng & kỹ thuật.", en: "Tip: Click 'Recommended Preset' to apply the safest balanced optimization profile for office and technician PCs." },
  },
  {
    ui: { vi: ["Chọn bản Office (2024 / 2021 / 365), 64-bit & ngôn ngữ", "Tick 'Chỉ cài Word/Excel/PPT' hoặc kèm Project/Visio", "Bấm 'Tải & Cài Đặt Office Ngay (MS CDN)'", "Dùng 'Kiểm Tra Bản Quyền' hoặc 'QuickRepair' khi gặp lỗi"], en: ["Choose Office edition (2024/2021/365), 64-bit & language", "Check 'Core Apps Only' or include Project/Visio", "Click 'Download & Install Office (MS CDN)'", "Use 'Inspect License' or 'QuickRepair' for maintenance"] },
    logs: ["[ODT] Generated official Microsoft configuration.xml", "[CDN] Downloading Office Deployment Tool...", "[Install] Deploying Word, Excel, PowerPoint (x64)", "[OK] Office installed cleanly — zero crack traces"],
    tip: { vi: "Mẹo: Tùy chọn 'Chỉ cài bộ Core' giúp tiết kiệm hơn 2 GB ổ cứng và cài nhanh gấp đôi so với bộ Office đầy đủ.", en: "Tip: Enabling 'Core Apps Only' saves over 2 GB of disk space and installs twice as fast." },
  },
  {
    ui: { vi: ["Chọn file ISO Windows gốc & phiên bản muốn trích xuất", "Chọn đường dẫn lưu file .iso đầu ra & thư mục Driver INF", "Cấu hình tài khoản Local, Bypass Win 11 & script hậu cài đặt", "Bấm 'Bắt Đầu Đóng Gói ISO' (dùng bộ tạo ISO thuần Rust)"], en: ["Pick source Windows .iso & target edition index", "Set output .iso path & optional INF driver folder", "Configure Local Account, Win 11 Bypass & post-install scripts", "Click 'Build Custom ISO' (Pure-Rust ISO9660/El Torito)"] },
    logs: ["[DISM] Exporting Index 6 (/Compress:max)...", "[DISM] Injecting INF drivers & autounattend.xml...", "[ISO] Pure-Rust Writer: ISO9660 L3 + Joliet + El Torito", "[OK] Bootable BIOS+UEFI Custom ISO created!"],
    tip: { vi: "Ưu điểm: Bộ tạo ISO thuần Rust hỗ trợ file install.wim > 4 GB và Dual-Boot BIOS+UEFI mà không cần cài Windows ADK.", en: "Advantage: The built-in Pure-Rust ISO writer supports >4 GB install.wim and BIOS+UEFI Dual-Boot with zero ADK dependency." },
  },
  {
    ui: { vi: ["Bấm 'Quét Phần Cứng & Driver' để liệt kê toàn bộ thiết bị PnP", "Tick 'Chỉ hiện thiết bị thiếu/lỗi Driver' để lọc nhanh", "Bấm 'Cài Driver WHQL' hoặc tra cứu trên Microsoft Update Catalog", "Dùng 'Backup Driver (DISM)' trước khi cài lại Windows"], en: ["Click 'Scan Hardware & Drivers' to list all PnP devices", "Check 'Show missing/error only' to isolate issues", "Click 'Install WHQL' or search Microsoft Update Catalog", "Run 'Backup Drivers (DISM)' before reinstalling Windows"] },
    logs: ["[PnP] Scanned 166 hardware devices", "[Filter] 2 devices missing drivers (PCI / Audio)", "[DISM] Exported 34 third-party INF packages", "[OK] Driver backup & WHQL install complete"],
    tip: { vi: "Mẹo: Luôn sao lưu Driver bằng DISM ra ổ D: trước khi cài lại Windows cho laptop đời mới (Wi-Fi, Touchpad, Intel VMD).", en: "Tip: Always export third-party INF drivers to D: before reinstalling modern laptops (Wi-Fi, Touchpad, Intel VMD)." },
  },
  {
    ui: { vi: ["Xem dung lượng RAM trực tiếp & bấm 'Giải Phóng RAM' (Win32)", "Chọn mức test (32–512 MB) & bấm 'Test RAM Nhanh'", "Bấm 'Quét Ổ Cứng & RAM' để đọc S.M.A.R.T và từng khe RAM", "Bấm 'Quét Rác Hệ Thống' → tích chọn 7 nhóm rác → 'Dọn Ngay'"], en: ["Monitor RAM live & click 'Purge Standby RAM' (Win32)", "Pick size (32–512 MB) & run 'Quick RAM Test'", "Click 'Scan Disks & RAM' for S.M.A.R.T & DIMM specs", "Click 'Scan System Junk' → pick 7 groups → 'Clean Selected'"] },
    logs: ["[Win32] Purged 2.1 GB Standby RAM cleanly", "[RAM] 4-pattern test (0x55/0xAA/0xFF/0x00): PASS", "[SMART] NVMe SSD Health: 97% · Temp: 39°C", "[Clean] Freed 4.35 GB across 7 junk categories"],
    tip: { vi: "An toàn: 7 danh mục dọn rác chỉ xóa file tạm/cache an toàn, tuyệt đối không đụng vào tài liệu cá nhân.", en: "Safe: All 7 cleanup categories strictly target caches and temp files — never touching personal documents." },
  },
  {
    ui: { vi: ["Bấm 'Quét Phân Vùng' để xem danh sách ổ đĩa & dung lượng trống", "Chọn ổ cần thao tác (VD: C: hoặc D:)", "Nhập dung lượng tách (GB) & nhãn ổ mới → bấm 'Tách Ổ Mới'", "Xác nhận trên hộp thoại cảnh báo để thực thi an toàn"], en: ["Click 'Scan Partitions' to inspect volumes & free space", "Select target drive (e.g., C: or D:)", "Enter split size (GB) & new label → click 'Split New Drive'", "Confirm inside the safety modal to execute"] },
    logs: ["[Disk] Detected C: (237 GB NTFS) · D: (238 GB NTFS)", "[Guard] Enforcing >= 35 GB minimum floor on C:", "[Split] Shrunk C: by 50 GB → Created E: (Data)", "[OK] Partition operation completed safely"],
    tip: { vi: "Bảo vệ: App tự khóa sàn tối thiểu 35 GB cho ổ C: và luôn hiện cảnh báo đỏ trước khi xóa phân vùng dữ liệu.", en: "Guardrail: Enforces a 35 GB minimum safety floor on C: and always shows a red confirmation modal before deleting volumes." },
  },
  {
    ui: { vi: ["Cắm USB Flash & bấm 'Quét USB' (chỉ hiện ổ USB Removable)", "Chọn chế độ: USB Cài Windows hoặc USB WinPE 2 phân vùng ẩn", "Chọn file ISO Windows (tự cắt install.wim > 4 GB khi dùng FAT32)", "Bấm nút tạo USB & xác nhận trên popup cảnh báo format"], en: ["Plug in USB drive & click 'Scan USB' (Removable only)", "Choose Windows Boot USB or Dual-Partition WinPE", "Select Windows ISO (auto-splits >4 GB WIM on FAT32)", "Click Create USB & confirm the format warning modal"] },
    logs: ["[USB] Found Disk 2: SanDisk Ultra 32 GB (Removable)", "[Format] Initialized GPT / FAT32 (WIN_BOOT)", "[DISM] Splitting install.wim (5.1 GB) → install.swm", "[OK] Bootable USB ready for UEFI & Legacy!"],
    tip: { vi: "An toàn: Bộ lọc BusType='USB' đảm bảo không bao giờ hiển thị hoặc format nhầm ổ cứng chứa hệ điều hành.", en: "Safety: Strict BusType='USB' filtering guarantees internal OS disks are never listed or formatted by mistake." },
  },
  {
    ui: { vi: ["Bấm 'Quét Trạng Thái BitLocker' để kiểm tra toàn bộ ổ đĩa", "Nếu ổ đang tắt → bấm 'Bật Mã Hóa BitLocker' (tự sinh Recovery Key)", "Nếu ổ đang bật → bấm 'Tắt & Giải Mã BitLocker' & xác nhận", "Bấm 'Xuất Recovery Key (.txt)' để lưu khóa khôi phục an toàn"], en: ["Click 'Scan BitLocker Status' to inspect all volumes", "If Off → click 'Enable BitLocker' (auto 48-digit key)", "If Encrypted → click 'Decrypt & Disable' & confirm", "Click 'Export Recovery Key (.txt)' to save safely"] },
    logs: ["[BDE] C: Protection Off · Fully Decrypted (0%)", "[BDE] Enabled BitLocker + 48-digit Recovery Password", "[Key] Saved BitLocker_Key_C.txt to backup folder", "[OK] BitLocker status updated on Top Bar"],
    tip: { vi: "Quan trọng: Khi bật BitLocker, hãy luôn lưu file Recovery Key (.txt) sang USB hoặc ổ khác để phòng quên mật khẩu.", en: "Important: Whenever enabling BitLocker, always export and store the .txt Recovery Key on a separate drive or USB." },
  },
  {
    ui: { vi: ["Gõ từ khóa vào ô 'Lọc nhanh tác vụ' (VD: mạng, store, 360, sfc)", "Chọn tác vụ cần sửa trong danh sách 24 công cụ kỹ thuật", "Bấm '▶ Chạy' và xác nhận trên hộp thoại an toàn", "Theo dõi kết quả từng dòng lệnh ở bảng Console bên phải"], en: ["Filter 24 tasks by keyword (e.g., network, store, 360, sfc)", "Locate the repair task you need", "Click '▶ Run' and confirm in the prompt", "Watch real-time command output in the right Console"] },
    logs: ["=== Reset Network & DNS (Winsock/IP) ===", "Resetting Winsock Catalog... OK!", "Successfully flushed the DNS Resolver Cache.", "[OK] Network stack reset completed!"],
    tip: { vi: "Mẹo: Dùng nút 'Copy' ở góc trên Console để chép nhanh toàn bộ nhật ký sửa lỗi gửi cho khách hàng hoặc lưu hồ sơ.", en: "Tip: Use the 'Copy' button on the Console header to copy full repair logs for service tickets." },
  },
  {
    ui: { vi: ["Kiểm tra dung lượng 8 thư mục người dùng (Desktop, Docs, Zalo...)", "Tích chọn các thư mục cần sao lưu & chọn thư mục đích (VD: D:\\AllTech_Backup)", "Bấm 'Bắt Đầu Sao Lưu Ngay (Robocopy /MT:8)'", "Khi cần khôi phục: chọn thư mục backup → bấm 'Phục Hồi Về Máy Này'"], en: ["Review sizes of 8 user folders (Desktop, Docs, Zalo...)", "Check desired folders & pick destination (e.g., D:\\AllTech_Backup)", "Click 'Start Backup Now (Robocopy /MT:8)'", "To restore: pick backup folder → click 'Restore to This PC'"] },
    logs: ["[Robocopy /MT:8] Backing up Desktop (1.2 GB)...", "[Robocopy /MT:8] Backing up Documents & Bookmarks...", "[RestorePoint] Created 'AllTechnician Safe Backup'", "[OK] Backup finished with 0 errors!"],
    tip: { vi: "Tốc độ: Robocopy 8 luồng song song giúp sao lưu hàng chục nghìn file nhỏ nhanh gấp 3–5 lần copy Windows thông thường.", en: "Speed: 8-thread Robocopy copies thousands of small user files 3–5x faster than standard Explorer copy." },
  },
  {
    ui: { vi: ["Bấm 'Quét máy in' để xem danh sách máy in đang cài & Spooler", "Bấm 'Fix 6 Bước Share LAN' để xử lý lỗi 0x0000011b / 0x00000709", "Dùng 'Lưu Credential LAN' hoặc 'Tạo Local Port UNC' nếu cần", "Lọc theo hãng trong kho 41 Driver máy in → bấm 'Tải Hãng'"], en: ["Click 'Scan Printers' to view installed printers & Spooler", "Run '6-Step LAN Share Fix' for 0x0000011b / 0x00000709", "Use 'Save LAN Credentials' or 'Create Local UNC Port'", "Filter 41 official printer drivers → click 'Official Page'"] },
    logs: ["[Fix] Applied RpcAuthnLevelPrivacyEnabled = 0", "[Fix] Restarted Print Spooler service cleanly", "[LAN] Saved printer credentials & UNC port", "[OK] LAN printer sharing restored!"],
    tip: { vi: "Mẹo: Có sẵn nút sửa riêng cho máy in quốc dân Canon LBP 2900 / 3000 (CAPT) khi bị treo hàng đợi in.", en: "Tip: Includes a dedicated repair tool for Canon LBP 2900 / 3000 CAPT spooler hangs." },
  },
  {
    ui: { vi: ["Bấm 'Kiểm Tra Bản Quyền & Crack' để quét Windows & BIOS OEM Key", "Xem tình trạng kích hoạt (Licensed) và danh sách dấu vết KMS/Ohook", "Nếu máy có Key OEM trong BIOS → bấm 'Kích Hoạt Bằng Key OEM'", "Nếu phát hiện crack → bấm 'Gỡ Sạch KMS / Crack / Ohook' & xác nhận"], en: ["Click 'Inspect License & Cracks' to scan Windows & BIOS key", "Review activation status & detected KMS/Ohook traces", "If BIOS OEM Key exists → click 'Activate Using OEM Key'", "If crack traces found → click 'Deep Clean KMS / Ohook'"] },
    logs: ["[BIOS] Found OEM Product Key: XXXXX-XXXXX-3V66T", "[slmgr] Windows 11 Pro · RETAIL · Permanently Activated", "[Scan] KMS / Ohook traces: 0 (Clean)", "[OK] System licensing verified clean!"],
    tip: { vi: "Mẹo: Rất hữu ích khi bàn giao máy cho doanh nghiệp cần đảm bảo bản quyền sạch không còn dịch vụ KMS chạy ngầm.", en: "Tip: Ideal for enterprise handovers requiring clean, KMS-free Windows & Office activation." },
  },
  {
    ui: { vi: ["Chọn giao diện Tối (Graphite Dark) hoặc Sáng (Alabaster Light)", "Chuyển đổi tức thì ngôn ngữ Tiếng Việt / English (tự lưu JSON)", "Chuyển chế độ DRY-RUN / REAL MODE (có popup cảnh báo an toàn)", "Đổi thư mục tải ISO mặc định & xem thông tin tác giả ở thẻ About"], en: ["Switch between Graphite Dark & Alabaster Light themes", "Toggle Vietnamese / English instantly (auto-saved)", "Toggle DRY-RUN / REAL MODE (with safety confirmation)", "Set default ISO folder & inspect Author/License About card"] },
    logs: ["[Prefs] Saved Config/ui_prefs.json (Dark, VI/EN)", "[Paths] Default ISO Dir updated", "[About] AllTechnician v1.0.0 · MIT License · Tuấn Minh", "[OK] Settings synchronized across all 16 screens"],
    tip: { vi: "Mọi cài đặt giao diện, ngôn ngữ và thư mục đều được tự động lưu vào Config/ui_prefs.json ngay khi bạn bấm.", en: "All theme, language, and folder choices persist immediately to Config/ui_prefs.json." },
  },
];

const featureGrid = document.getElementById("featureGrid");
const searchInput = document.getElementById("featureSearch");
const langBtn = document.getElementById("langToggle");
const themeBtn = document.getElementById("themeToggle");

function applyTheme() {
  document.documentElement.setAttribute("data-theme", currentTheme);
  localStorage.setItem("alltech_theme", currentTheme);
  const dict = I18N[currentLang];
  themeBtn.textContent = currentTheme === "dark" ? dict.theme_light : dict.theme_dark;
}

function applyLang() {
  document.documentElement.lang = currentLang;
  localStorage.setItem("alltech_lang", currentLang);
  const dict = I18N[currentLang];
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (dict[key]) el.textContent = dict[key];
  });
  searchInput.placeholder = dict.search_ph;
  langBtn.textContent = currentLang.toUpperCase();
  themeBtn.textContent = currentTheme === "dark" ? dict.theme_light : dict.theme_dark;
  renderFeatures();
  renderGuideSidebar();
  renderGuideStage();
}

function renderFeatures() {
  const q = currentQuery.trim().toLowerCase();
  const list = FEATURES.filter((f) => {
    const catOk = currentCat === "all" || f.cat === currentCat;
    const data = f[currentLang];
    const qOk = !q ||
      data.title.toLowerCase().includes(q) ||
      data.desc.toLowerCase().includes(q) ||
      f.code.toLowerCase().includes(q);
    return catOk && qOk;
  });

  featureGrid.innerHTML = "";
  list.forEach((f) => {
    const data = f[currentLang];
    const card = document.createElement("article");
    card.className = "card feature-card";
    card.innerHTML = `
      <div class="feature-card-top">
        <div class="feature-card-title">
          <span class="mc-code ${f.color}">${f.code}</span>
          <h3>${data.title}</h3>
        </div>
        <span class="arrow">→</span>
      </div>
      <p>${data.desc}</p>
    `;
    card.addEventListener("click", () => openModal(f, FEATURES.indexOf(f)));
    featureGrid.appendChild(card);
  });
}

const modal = document.getElementById("featureModal");
const modalCode = document.getElementById("modalCode");
const modalTitle = document.getElementById("modalTitle");
const modalDesc = document.getElementById("modalDesc");
const modalBullets = document.getElementById("modalBullets");

function openModal(f, idx) {
  activeModalIdx = idx >= 0 ? idx : 0;
  const data = f[currentLang];
  modalCode.className = `mc-code ${f.color}`;
  modalCode.textContent = f.code;
  modalTitle.textContent = data.title;
  modalDesc.textContent = data.desc;
  modalBullets.innerHTML = data.bullets.map((b) => `<li>${b}</li>`).join("");
  modal.classList.remove("hidden");
}

function closeModal() {
  modal.classList.add("hidden");
}

document.getElementById("modalClose").addEventListener("click", closeModal);
document.getElementById("modalBackdrop").addEventListener("click", closeModal);
document.getElementById("modalJumpGuide").addEventListener("click", () => {
  closeModal();
  selectGuide(activeModalIdx, true);
  document.getElementById("guides").scrollIntoView({ behavior: "smooth" });
});
document.addEventListener("keydown", (e) => { if (e.key === "Escape") closeModal(); });

// Interactive Step-by-Step Guide Engine (16/16 features)
const guideListEl = document.getElementById("guideList");
const guideCodeEl = document.getElementById("guideCode");
const guideTitleEl = document.getElementById("guideFeatureTitle");
const guideSubEl = document.getElementById("guideFeatureSubtitle");
const guideCanvasEl = document.getElementById("guideVisualCanvas");
const guideStepsEl = document.getElementById("guideSteps");
const guideTipEl = document.getElementById("guideTipText");
const guidePlayBtn = document.getElementById("guidePlayBtn");
const guideCounterEl = document.getElementById("guideStepCounter");
const guideProgFill = document.getElementById("guideProgressFill");
const gvfWinTitle = document.getElementById("gvfWindowTitle");

function stopGuideAutoPlay() {
  if (guideTimer) {
    clearInterval(guideTimer);
    guideTimer = null;
  }
  guidePlayBtn.textContent = I18N[currentLang].guide_play;
}

function startGuideAutoPlay() {
  stopGuideAutoPlay();
  guidePlayBtn.textContent = I18N[currentLang].guide_pause;
  guideTimer = setInterval(() => {
    activeGuideStep = (activeGuideStep + 1) % 4;
    renderGuideStage();
  }, 2200);
}

function selectGuide(idx, autoPlay = false) {
  activeGuideIdx = idx;
  activeGuideStep = 0;
  renderGuideSidebar();
  renderGuideStage();
  if (autoPlay) startGuideAutoPlay();
  else stopGuideAutoPlay();
}

function renderGuideSidebar() {
  guideListEl.innerHTML = "";
  FEATURES.forEach((f, idx) => {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `guide-nav-item${idx === activeGuideIdx ? " active" : ""}`;
    btn.innerHTML = `<span class="mc-code ${f.color}">${f.code}</span><span>${idx + 1}. ${f[currentLang].title}</span>`;
    btn.addEventListener("click", () => selectGuide(idx, false));
    guideListEl.appendChild(btn);
  });
}

function renderGuideStage() {
  const f = FEATURES[activeGuideIdx];
  const g = GUIDES[activeGuideIdx];
  const fd = f[currentLang];
  const steps = g.ui[currentLang];
  const stepPrefix = currentLang === "vi" ? "Bước" : "Step";

  guideCodeEl.className = `mc-code ${f.color}`;
  guideCodeEl.textContent = f.code;
  guideTitleEl.textContent = `${activeGuideIdx + 1}. ${fd.title}`;
  guideSubEl.textContent = fd.desc;
  gvfWinTitle.textContent = `AllTechnician v1.0.0 — ${fd.title}`;
  guideCounterEl.textContent = `${activeGuideStep + 1} / ${steps.length}`;
  guideProgFill.style.width = `${((activeGuideStep + 1) / steps.length) * 100}%`;
  guidePlayBtn.textContent = guideTimer ? I18N[currentLang].guide_pause : I18N[currentLang].guide_play;

  // Render live visual mock canvas with highlighted current step
  const leftLabel = currentLang === "vi" ? "Khu vực thao tác trực quan" : "Interactive Control Pane";
  const rightLabel = currentLang === "vi" ? "Nhật ký thời gian thực (Console)" : "Live Execution Console";
  guideCanvasEl.innerHTML = `
    <div class="gvf-pane">
      <div class="gvf-pane-title">${leftLabel}</div>
      ${steps
        .map(
          (txt, i) => `
        <div class="gvf-item${i === activeGuideStep ? " focus" : ""}">
          <span>${txt}</span>
          <span class="gvf-step-num">${i + 1}</span>
        </div>`
        )
        .join("")}
    </div>
    <div class="gvf-terminal">
      <div>
        <div class="gvf-term-head">${rightLabel}</div>
        <div class="gvf-term-lines">
          ${g.logs
            .map(
              (line, i) =>
                `<div class="gvf-term-line${i <= activeGuideStep ? " active" : ""}">${line}</div>`
            )
            .join("")}
        </div>
      </div>
      <div class="gvf-term-line active">● ${stepPrefix} ${activeGuideStep + 1}/${steps.length}</div>
    </div>
  `;

  // Render clickable step cards
  guideStepsEl.innerHTML = "";
  steps.forEach((txt, i) => {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `guide-step-card${i === activeGuideStep ? " active" : ""}`;
    btn.innerHTML = `
      <span class="gvf-step-num">${i + 1}</span>
      <div><b>${stepPrefix} ${i + 1}</b><span>${txt}</span></div>
    `;
    btn.addEventListener("click", () => {
      stopGuideAutoPlay();
      activeGuideStep = i;
      renderGuideStage();
    });
    guideStepsEl.appendChild(btn);
  });

  guideTipEl.textContent = g.tip[currentLang];
}

guidePlayBtn.addEventListener("click", () => {
  if (guideTimer) stopGuideAutoPlay();
  else startGuideAutoPlay();
});

document.querySelectorAll(".tab").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((t) => t.classList.remove("active"));
    btn.classList.add("active");
    currentCat = btn.getAttribute("data-cat");
    renderFeatures();
  });
});

searchInput.addEventListener("input", (e) => {
  currentQuery = e.target.value;
  renderFeatures();
});

langBtn.addEventListener("click", () => {
  currentLang = currentLang === "vi" ? "en" : "vi";
  applyLang();
});

themeBtn.addEventListener("click", () => {
  currentTheme = currentTheme === "dark" ? "light" : "dark";
  applyTheme();
});

applyTheme();
applyLang();
