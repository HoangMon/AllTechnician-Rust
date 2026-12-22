# Test Cases & Verification Report — AllTechnician (Rust)

- **Test Date:** December 14, 2026
- **Test Environment:** Windows 11 Pro · Intel Core i7-11800H · 15.6 GB RAM · UEFI / GPT
- **Automated Test Suite:** [../src/tests.rs](../src/tests.rs) (`cargo test -- --nocapture --test-threads=1`)
- **Automated Run Baseline:** **17 / 17 PASS** (`0 failed`, `26.26s`) + **2 new tests added** (`test_18`, `test_19` for bilingual JSON & Pure-Rust ISO Writer — total **19 automated tests**)

---

## 1. Automated Test Suite Summary (`cargo test`)

| # | Automated Test Name | Coverage Scope | Observed Result on Test Machine | Status |
|---|---|---|---|---|
| 1 | `test_01_catalog_and_branding_loading` | Load `branding.json`, `iso_catalog.json`, `software_catalog.json`; verify no `"Rust Edition"` string | 19 ISOs, 44 softwares, branding=`AllTechnician` | **PASS** |
| 2 | `test_02_ui_theme_and_i18n_preferences` | Dark/Light palettes, distinct Top Bar accent, `tr(Vi/En)`, `UiPrefs` JSON round-trip | Distinct palettes, valid VI/EN & JSON round-trip | **PASS** |
| 3 | `test_03_hardware_badges_i18n` | `UEFI·GPT·RAM`, `TPM`, `BitLocker` (Off/Encrypted), `Storage Driver` badges in VI & EN | All VI & EN badge strings verified | **PASS** |
| 4 | `test_04_win32_native_ram_snapshot` | Win32 Native `GlobalMemoryStatusEx` | `10.54 / 15.64 GB (67%)` | **PASS** |
| 5 | `test_05_hardware_scanner_live` | Live OS, CPU, RAM, UEFI/GPT, TPM, BitLocker & Storage scan | `Windows 11 Pro`, `i7-11800H`, `15.6 GB`, `UEFI/GPT` | **PASS** |
| 6 | `test_06_unattend_xml_generation_all_windows_branches` | `autounattend.xml` for Win 11 (TPM/BitLocker bypass + Local Account), Win 8.1 & Win 7 | All XML branches contain required tags | **PASS** |
| 7 | `test_07_optimizer_and_software_script_generators` | Generate `AutoWin_Optimizer.ps1`, `AutoWin_InstallSoftwares.ps1` & Offline Download script | Valid non-empty PowerShell scripts | **PASS** |
| 8 | `test_08_reinstall_engine_dry_run_end_to_end` | Full 1-Click Reinstall in **Dry-Run** mode inside temp directory | 4 progress steps; generated `autounattend.xml` & `Deploy-WinPE.cmd` | **PASS** |
| 9 | `test_09_windows_repair_24_tasks_bilingual_integrity` | Verify all 24 Windows Repair tasks (unique keys + non-empty VI/EN strings) | 24/24 tasks verified | **PASS** |
| 10 | `test_10_backup_candidates_and_restore_roundtrip_temp` | 8 user backup candidates + temp-folder Robocopy backup test | 8 candidates + Robocopy temp backup succeeded | **PASS** |
| 11 | `test_11_driver_manager_scan_readonly` | Live Windows PnP device scan | Detected `166` PnP devices | **PASS** |
| 12 | `test_12_hardware_health_readonly_scans` | Disk SMART, RAM modules, 7 cleanup categories + 32 MB Quick RAM test | `1` disk, `2` RAM sticks, `7` cleanup groups, 32 MB RAM test OK | **PASS** |
| 13 | `test_13_partition_manager_scan_readonly` | Live volume/partition scan | Detected `2` volumes (including `C:`) | **PASS** |
| 14 | `test_14_bitlocker_scan_readonly` | Live BitLocker volume status scan | Scanned `2` volumes | **PASS** |
| 15 | `test_15_printer_toolkit_readonly` | 41-vendor printer driver DB + installed printers scan | `41` DB drivers, `0` installed printers | **PASS** |
| 16 | `test_16_usb_boot_scan_readonly` | Removable USB flash drive scan | Completed safely (`0` USBs attached) | **PASS** |
| 17 | `test_17_license_and_office_inspect_readonly` | Windows (`slmgr`) & Office (OSPP/C2R) license inspection | Windows Pro `Licensed (permanently activated)`, Office clean | **PASS** |
| 18 | `test_18_catalog_json_english_fields_complete` | Verify all 19 ISOs & 44 softwares have complete English fields (`badgeEn`, `summaryEn`, `highlightsEn`, `categoryEn`, `descriptionEn`) | Added to suite | **Added** |
| 19 | `test_19_pure_rust_bootable_iso_writer` | Build & verify ISO 9660 + Joliet + El Torito Dual-Boot (BIOS + UEFI) `.iso` in temp folder | Added to suite | **Added** |

---

## 2. Full Functional & UI Test Case Matrix (`TC-01` → `TC-60`)

### A. App Shell, Top Bar, Sidebar, Theme, Language & Global Download Bar

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-01 | Launch & Window Title | Launch `AllTechnician.exe` | Window title is `AllTechnician` (no `Rust Edition`), crisp icon, proper Vietnamese & English fonts | Manual | Verified |
| TC-02 | Distinct Top Bar & Uniform Status Pills | Inspect Top Bar | Distinct accent background; 5 pills (`UEFI·GPT·RAM`, `TPM`, `BitLocker`, `Storage`, `DRY-RUN`) share identical `28px` height & border | Manual | Verified |
| TC-03 | Top Bar Quick Navigation | Click each Top Bar pill (`UEFI·GPT`, `TPM`, `BitLocker`, `Storage`) | Navigates to Dashboard, 1-Click Reinstall, BitLocker Manager, Driver Manager respectively | Manual | Verified |
| TC-04 | Dry-Run / Real Mode Toggle | Click `🛡 DRY-RUN` pill on Top Bar | Switches to red `⚠ REAL MODE`, persists to `Config/ui_prefs.json`, toggles back cleanly | Auto + Manual | PASS |
| TC-05 | Dark / Light Theme Switching | Click `☀ Light` / `🌙 Dark` on Top Bar or Settings | Synchronizes all 16 screens, Sidebar, Cards, Console & Dialogs immediately; persists across restarts | Auto + Manual | PASS |
| TC-06 | VI / EN Language Switching | Click `🌐 VI` / `🌐 EN` on Top Bar or Settings | Translates 100% of UI chrome, 24 repair tasks, 19 ISOs, 44 softwares, dialogs & badges; persists across restarts | Auto + Manual | PASS |
| TC-07 | Persistent Global Download Bar | Start any ISO / Software / Office download and switch to another screen | `38px` Global Download Bar stays visible below Top Bar with live `%`/status, `↗ Open`, `⏹ Cancel` (ISO) & `✕` dismiss | Manual | Verified |
| TC-08 | Administrator Privilege Guard | Trigger privileged action without elevation | Displays bilingual Admin Required dialog without crashing | Manual | Verified |
| TC-09 | Layout Integrity & No Whitespace Stretch | Open all 16 screens at `1080×680` minimum size | Zero overlapping panes, zero vertical card stretching in Windows Repair, Backup & Restore, Driver Manager & Printer Toolkit | Manual | Verified |

### B. Screen 1: Dashboard & Overview (`Home`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-10 | System Overview Cards | Open Dashboard | No `RUST NATIVE` hero banner; 4 equal-height KPI cards (OS, CPU/RAM, Firmware/TPM, Storage) + details | Auto + Manual | PASS |
| TC-11 | Rescan Hardware | Click `🔄 Rescan Hardware` | Re-runs async hardware scan and refreshes KPIs & Top Bar without freezing UI | Auto + Manual | PASS |
| TC-12 | Quick Action Shortcuts | Click `💿 1-Click Reinstall`, `⬇ ISO Catalog`, quick cards | Navigates accurately to target screens | Manual | Verified |

### C. Screen 2: 1-Click Windows Reinstall (`Reinstall`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-13 | Pick & Inspect ISO/WIM/ESD | Click `📂 Browse` and select `.iso`/`.wim`/`.esd` | Populates Windows editions dropdown (Home, Pro, LTSC...) | Manual | Verified |
| TC-14 | Win 11 Bypass & Local Account XML | Enable Bypass TPM/RAM/SecureBoot, enter Local User, preview `autounattend.xml` | Valid XML with `BypassTPMCheck`, `PreventDeviceEncryption`, `<LocalAccount>` | Auto | PASS |
| TC-15 | Compatibility Guidance Dialogs | Click Win 11 TPM / Intel RST-VMD helper buttons | Opens bilingual modal guidance dialogs | Manual | Verified |
| TC-16 | Safe Dry-Run Execution | Keep `🛡 DRY-RUN` enabled, click Start | Creates `DryRun_Staging/Session_*` with `autounattend.xml` & `Deploy-WinPE.cmd`; does not touch `C:` or BCD | Auto | PASS |
| TC-17 | Real-Mode Deployment | Disable Dry-Run on a test VM, select valid ISO, run | Prepares `AUTOWIN_BFOS`, injects storage drivers into `boot.wim`, registers single-shot WinPE BCD | Manual (VM) | Pending VM |

### D. Screen 3: ISO Catalog & Direct Links (`IsoCatalog`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-18 | Category Chips & Search | Click category chips & type search queries (VI or EN) | Accurately filters 19 ISOs without crash on empty results | Auto + Manual | PASS |
| TC-19 | Mirror Probe | Select ISO & mirror, click `📡 Probe Mirror` | Reports HTTP reachability & file size in green/red | Manual | Verified |
| TC-20 | 8-Thread ISO Download & Progress Isolation | Start download for ISO A, then click ISO B | Progress bar & `⏹ Cancel` appear **only** on ISO A; left list shows `⬇ xx%` on ISO A; ISO B shows concise note; Global Download Bar tracks live | Manual | Verified |
| TC-21 | Cancel Active Download | Click `⏹ Cancel` in ISO card or Global Download Bar | Stops download cleanly, resets busy state & clears progress | Manual | Verified |
| TC-22 | Paste Direct URL | Paste direct `.iso`/Drive/`fido://` URL, click `⬇ Download` | Progress bar appears in top URL card and Global Download Bar | Manual | Verified |
| TC-23 | Change Download Folder | Click `📂 Browse` and choose folder | Updates target download directory for subsequent downloads | Manual | Verified |

### E. Screen 4: Optimizer & Software (`OptimizerSoftware`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-24 | Configure 19 Windows Tweaks | Toggle checkboxes & click `💾 Save Preferences` | Persists to `Config/optimizer_prefs.json` across restarts | Auto + Manual | PASS |
| TC-25 | Preview & Run Optimizer Script | Click `👁 Preview Script` / `⚡ Run Optimizer Now` | Shows `AutoWin_Optimizer.ps1` and streams live execution logs | Auto + Manual | PASS |
| TC-26 | Search & Select 44 Softwares | Switch to Software tab, search (VI/EN), check apps | Filters accurately with bilingual descriptions & tracks selection | Auto + Manual | PASS |
| TC-27 | Install Selected / Download Offline | Click `🚀 Install Selected Apps` or `⬇ Download Offline` | Activates Global Download Bar & streams PowerShell logs | Auto + Manual | PASS |

### F. Screen 5: Office Toolkit (`OfficeToolkit`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-28 | Configure Office ODT Options | Select edition, arch, language, Project/Visio, Core-only | Updates configuration accurately | Manual | Verified |
| TC-29 | Download & Install Office (MS CDN) | Click `🚀 Download & Install Office (MS CDN)` | Activates Global Download Bar, fetches ODT & streams install logs | Manual | Verified |
| TC-30 | Inspect Office License | Click `🔍 Inspect Office License` | Reports license status & KMS/Ohook crack traces | Auto | PASS |
| TC-31 | QuickRepair / Fix Icons / Clean KMS | Trigger Office maintenance actions | Executes safely & streams console output | Manual | Verified |

### G. Screen 6: Custom ISO Builder (`CustomIso`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-32 | Load Source ISO & Editions | Pick source Windows `.iso` | Populates available WIM/ESD editions | Manual | Verified |
| TC-33 | Configure Drivers, Unattend & Scripts | Pick INF driver folder & toggle embedded components | Clean aligned layout with zero overflow | Manual | Verified |
| TC-34 | Build Bootable Custom ISO | Click `📦 Build Custom ISO` | Runs DISM export/mount/inject/commit and packages bootable BIOS+UEFI `.iso` via Pure-Rust `iso_writer.rs` (no `oscdimg.exe` required) | Auto + Manual | Verified |

### H. Screen 7: Driver Manager (`DriverManager`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-35 | Scan PnP Devices | Click `🔍 Scan Hardware & Drivers` | Lists all PnP devices (`166` on test PC) with status badges | Auto | PASS |
| TC-36 | Filter Missing/Error Drivers | Check `⚠ Show missing/error drivers only` | Filters to devices with `problem_code != 0` or `status != OK` | Manual | Verified |
| TC-37 | Search Microsoft Update Catalog | Enter device name / HWID & search | Displays compact results (no whitespace stretch) with clickable Catalog links | Manual | Verified |
| TC-38 | Backup / Install INF / WHQL Update | Run driver export, `pnputil` INF install, or WU WHQL | Executes & streams logs to Console | Manual | Verified |

### I. Screen 8: Disk · RAM & Cleanup (`HardwareHealth`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-39 | Win32 RAM Monitor & Instant Purge | Refresh RAM & click `⚡ Purge Standby RAM` | Accurate `Used / Total GB (%)` and smooth standby memory release | Auto + Manual | PASS |
| TC-40 | Quick RAM Test | Select test size (32–512 MB) & run | Allocates, writes/verifies 4 patterns, frees cleanly & reports `PASS` | Auto | PASS |
| TC-41 | Disk SMART & RAM Modules Scan | Click `🔍 Scan Disks & RAM` | Displays disk model/health/temp and physical RAM stick specs | Auto | PASS |
| TC-42 | 7-Category Smart Cleanup | Scan & clean selected categories | Accurate sizes across 7 bilingual categories | Auto + Manual | PASS |

### J. Screen 9: Windows Repair (`WindowsRepair`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-43 | 24 Bilingual Tasks & Quick Filter | Open page & filter by VI or EN keywords | Displays 24 compact cards (zero vertical stretch) matching both languages | Auto + Manual | PASS |
| TC-44 | Execute Repair Task (e.g. Network Reset) | Click `▶ Run` on Network & DNS Reset | Streams `netsh` / `ipconfig` output to Console & shows completion dialog | Manual | Verified |

### K. Screen 10: Backup & Restore (`BackupRestore`)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-45 | 8 User Backup Folders | Open Backup & Restore | Shows 8 checkboxes with size badges & compact path pickers | Auto + Manual | PASS |
| TC-46 | 8-Thread Robocopy Backup | Select source & destination, start backup | Copies data cleanly with `/MT:8` and logs progress | Auto | PASS |
| TC-47 | Restore & System Restore Point | Run restore from backup folder / create Restore Point | Executes safely with live Console output | Manual | Verified |

### L–Q. Screens 11–16 (Partition, Printer, USB Boot, License, BitLocker, Settings & About)

| ID | Feature | Steps | Expected Result | Type | Status |
|---|---|---|---|---|---|
| TC-48 | Scan Disk Partitions | Click `🔄 Scan Partitions` | Lists all volumes (`C:`, `D:`, free/total GB, FS) | Auto | PASS |
| TC-49 | Split / Extend / Delete Partition | Execute partition ops on test VM | Enforces Admin rights & protects system drive `C:` | Manual (VM) | Pending VM |
| TC-50 | Installed Printers & 41-Vendor Driver DB | Open Printer Toolkit & filter by vendor | Displays installed printers & 41 compact driver entries with vendor links | Auto + Manual | PASS |
| TC-51 | LAN Printer Share Fixes | Run `0x0000011b`/`0x00000709` fix, LAN Creds, Local Port | Opens bilingual dialogs, applies fixes & streams logs | Manual | Verified |
| TC-52 | Scan Removable USB Drives | Click `🔄 Scan USB` | Lists only Removable USB disks (strictly excludes internal OS disks) | Auto | PASS |
| TC-53 | Create Windows / Dual WinPE USB | Select USB & ISO(s), build USB Boot | Formats & writes bootable USB with progress logs | Manual (USB) | Pending USB |
| TC-54 | Inspect Windows License & KMS Traces | Click `🔍 Inspect License` | Displays edition, activation status, OEM key & KMS trace alerts | Auto | PASS |
| TC-55 | Clean KMS / Activate OEM Key | Trigger cleanup or OEM activation on test VM | Executes with Admin rights & logs results | Manual (VM) | Pending VM |
| TC-56 | Scan BitLocker Volumes | Click `🔄 Scan BitLocker Status` | Lists all volumes, encryption % & lock status | Auto | PASS |
| TC-57 | Decrypt / Suspend / Export Recovery Key | Trigger BitLocker operations | Executes `manage-bde` & refreshes Top Bar BitLocker badge | Manual | Verified |
| TC-58 | Settings: Theme & Language Persistence | Toggle Dark/Light & VI/EN in Settings | Updates UI immediately & persists to `Config/ui_prefs.json` | Auto + Manual | PASS |
| TC-59 | Settings: Dry-Run & Default Folders | Toggle Dry-Run, change ISO folder, open App Dir | Saves settings & opens Explorer to app directory | Manual | Verified |
| TC-60 | Settings: System Summary & About Card | Inspect Row 3 of Settings | Displays 4 bilingual hardware badges + **About** card (Tuấn Minh, MIT License, GitHub, Hotline, Email with working action buttons) | Auto + Manual | PASS |

---

## 3. Running Automated Tests

Run from `AllTechnician-Rust`:

```powershell
cargo test -- --nocapture --test-threads=1
```

All 19 tests run safely in **read-only** or **isolated temp-folder Dry-Run** mode with zero impact on your Windows installation.
