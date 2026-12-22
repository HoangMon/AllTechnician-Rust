# SYSTEM SPECIFICATION & DESIGN DOCUMENTATION — ALLTECHNICIAN

> **All-in-One Windows Technician Toolkit**  
> **Platform:** Rust Native Desktop (`eframe / egui + Tokio + Win32 API`)  
> **Author & License:** **Tuấn Minh** (MIT License) · **GitHub:** https://github.com/HoangMon/AllTechnician-Rust · **Hotline:** `0336259175` · **Email:** `Pigger0512@gmail.com`  
> **App & Document Version:** `v1.0.0` · **Updated:** December 22, 2026

---

## TABLE OF CONTENTS

- [CHAPTER 1. INTRODUCTION](#chapter-1-introduction)
  - [1.1. Motivation & Rationale](#11-motivation--rationale)
  - [1.2. Objectives](#12-objectives)
  - [1.3. Application Scope](#13-application-scope)
  - [1.4. Research & Development Approach](#14-research--development-approach)
  - [1.5. Tools & Technologies](#15-tools--technologies)
- [CHAPTER 2. THEORETICAL BACKGROUND](#chapter-2-theoretical-background)
  - [2.1. Foundational Architecture Concepts](#21-foundational-architecture-concepts)
  - [2.2. Domain-Specific Technical Background](#22-domain-specific-technical-background)
  - [2.3. Input Data Analysis](#23-input-data-analysis)
  - [2.4. Processing Analysis](#24-processing-analysis)
  - [2.5. Output Data Analysis](#25-output-data-analysis)
- [CHAPTER 3. SYSTEM REQUIREMENTS ANALYSIS](#chapter-3-system-requirements-analysis)
  - [3.1. Problem Statement](#31-problem-statement)
  - [3.2. Stakeholders](#32-stakeholders)
  - [3.3. Context Diagram](#33-context-diagram)
  - [3.4. Software Requirements Specification (SRS)](#34-software-requirements-specification-srs)
  - [3.5. Scope & Constraints](#35-scope--constraints)
- [CHAPTER 4. SYSTEM SPECIFICATION & DESIGN](#chapter-4-system-specification--design)
  - [4.1. Use Case Diagram](#41-use-case-diagram)
  - [4.2. Activity Diagram](#42-activity-diagram)
  - [4.3. Sequence Diagram](#43-sequence-diagram)
  - [4.4. State Diagram](#44-state-diagram)
  - [4.5. Class Diagram](#45-class-diagram)
  - [4.6. Data Model & Data Dictionary](#46-data-model--data-dictionary)
- [CHAPTER 5. UI DESIGN, TESTING & EVALUATION](#chapter-5-ui-design-testing--evaluation)
  - [5.1. Overall UI Prototype Architecture](#51-overall-ui-prototype-architecture)
  - [5.2. Core Feature Design](#52-core-feature-design)
  - [5.3. Data Model & Simulated Storage Mechanism](#53-data-model--simulated-storage-mechanism)
  - [5.4. Notification & Logging Mechanism](#54-notification--logging-mechanism)
  - [5.5. UI Design Principles & Screen Organization](#55-ui-design-principles--screen-organization)
  - [5.10. UI Prototype Testing & Evaluation](#510-ui-prototype-testing--evaluation)
- [CHAPTER 6. CONCLUSION & FUTURE WORK](#chapter-6-conclusion--future-work)
  - [6.1. Achievements](#61-achievements)
  - [6.2. Limitations](#62-limitations)
  - [6.3. Future Directions](#63-future-directions)

---

# CHAPTER 1. INTRODUCTION

## 1.1. Motivation & Rationale

In day-to-day PC repair, IT helpdesk support, and enterprise Windows maintenance, technicians repeatedly execute fragmented workflows: inspecting hardware compatibility (UEFI/GPT, TPM 2.0, BitLocker, Intel RST/VMD), downloading Windows ISO images, creating bootable USBs or reinstalling Windows directly from disk, backing up user data, installing productivity suites (Office, browsers, utilities), managing drivers, repairing Windows/network/printer issues, and cleaning junk files.

Existing tools suffer from several common drawbacks:
1. **Tool fragmentation:** Technicians must carry dozens of separate utilities (Rufus, WinToHDD, CrystalDiskInfo, DISM++, Office Tool Plus, KMS cleaners, ad-hoc scripts), slowing down service turnaround and increasing human error.
2. **Heavy runtime dependencies:** Traditional .NET/WPF or Electron utilities require pre-installed runtimes (.NET 8, WebView2) and consume hundreds of megabytes of RAM, making them sluggish on older or freshly installed machines.
3. **Lack of safety guards & transparency:** Many automation scripts lack a safe simulation (*Dry-Run*) mode or real-time console output, risking accidental data loss.

**AllTechnician** addresses these challenges by re-engineering the entire technician suite natively in **Rust**, compiling into a single standalone executable (`AllTechnician.exe`, **~12.1 MB**, zero external runtime dependencies) that unifies **16 full-featured screens**.

## 1.2. Objectives

- **Unified technician workflow:** Consolidate 15 technical Windows modules plus a dedicated Settings & About screen into one cohesive desktop app.
- **Native performance & portability:** Compile to native x64 machine code with instant startup, minimal RAM footprint, and broad hardware compatibility (including legacy Basic Display Adapters via `wgpu` DX12/DX11/WARP fallback).
- **Safety-first engineering:** Enable **Dry-Run** by default for 1-Click Windows Reinstall, enforce **Administrator** privilege checks, protect the system volume `C:`, and restrict USB Boot targets strictly to Removable USB drives.
- **Modern UX:** Instant **Dark / Light Mode**, **100% Vietnamese / English bilingual UI & JSON catalogs**, a live Top Status Bar (`UEFI·GPT·RAM`, `TPM`, `BitLocker`, `Storage Driver`, `DRY-RUN`), and a persistent **Global Download Monitor Bar**.
- **Clean modular codebase:** Strict 4-layer architecture (`config`, `models`, `services`, `ui`) with externalizable JSON catalogs.

## 1.3. Application Scope

AllTechnician targets **Microsoft Windows 10 / Windows 11 (x64)** across two primary functional groups:

- **Group 1 — Windows Setup & Deployment:**
  1. Dashboard & Hardware Overview (`Home`).
  2. 1-Click Windows Reinstall from Disk — BFOS/WinPE (`Reinstall`).
  3. Windows ISO Catalog (19 ISOs) & 8-Thread Direct URL Downloader (`IsoCatalog`).
  4. Windows Optimizer (19 tweaks) & Automated Software Installer — 44 apps (`OptimizerSoftware`).
  5. Microsoft Office Toolkit — Official MS CDN ODT & Repair (`OfficeToolkit`).
  6. Custom ISO Builder with built-in Pure-Rust ISO 9660/Joliet/El Torito Writer (`CustomIso`).
- **Group 2 — Technician Toolkit:**
  7. Driver Scanner, WHQL Update, INF Backup/Restore & MS Update Catalog Search (`DriverManager`).
  8. Disk SMART Health, RAM Monitor/Purge, Quick RAM Stress Test & 7-Category Smart Cleanup (`HardwareHealth`).
  9. Windows Repair Toolkit — 24 One-Click System Fixes (`WindowsRepair`).
  10. User Data Backup & Restore — 8 folders via 8-Thread Robocopy & System Restore Point (`BackupRestore`).
  11. Disk & Partition Manager (`PartitionManager`).
  12. Printer Manager, 41-Vendor Driver Database & LAN Share Fix (`PrinterToolkit`).
  13. Bootable USB & Dual-Partition WinPE Creator (`UsbBoot`).
  14. Windows/Office License Inspector, KMS/Crack Cleaner & OEM Activation (`LicenseClean`).
  15. BitLocker Status Scanner, Decryption & Recovery Key Exporter (`BitLocker`).
  16. Settings & About (`Settings`).

## 1.4. Research & Development Approach

- **Domain Analysis:** Mapped real-world Windows servicing workflows into 18 clean, single-responsibility service modules.
- **Async Event-Driven Architecture:** Decoupled blocking system operations onto a multi-threaded `Tokio` runtime communicating with the `egui` UI thread via lock-free unbounded channels.
- **Iterative Verification:** Built an automated 19-test suite (`cargo test`) covering read-only diagnostics, Dry-Run staging, bilingual JSON integrity, and Pure-Rust ISO generation, backed by a 60-item manual/automated test matrix (`TEST_CASES_EN.md`).

## 1.5. Tools & Technologies

| Category | Technology / Crate | Role in System |
|---|---|---|
| Programming Language | **Rust (Edition 2021)** | Memory safety without GC, native performance, single-file `.exe` deployment |
| Desktop GUI | **eframe 0.31 / egui 0.31** (`wgpu`) | 60 FPS Immediate-Mode GUI, DPI scaling, native Segoe UI & Consolas fonts |
| Async Runtime | **Tokio 1.x** (`rt-multi-thread`) | Background execution for hardware scans, 8-thread downloads & OS commands |
| Networking | **reqwest 0.12** (`rustls-tls`), `futures-util` | Multi-threaded HTTP Range downloading, mirror probing, MS Catalog queries |
| OS Integration | **windows-sys 0.59**, PowerShell, DISM, BCDEdit, Robocopy, `manage-bde`, `slmgr` | Direct Win32 RAM/Firmware/Storage APIs, UAC elevation, native Windows tooling |
| Data & Config | **serde / serde_json**, `include_str!` | Dual-layer JSON persistence (`Config/`, `Data/`) with embedded binary fallback |
| Desktop Utilities | **rfd 0.15**, **arboard 3.7**, **winres 0.1** | Native file/folder pickers, clipboard copy, icon & UAC manifest embedding |

---

# CHAPTER 2. THEORETICAL BACKGROUND

## 2.1. Foundational Architecture Concepts

1. **Immediate-Mode GUI (`egui`):** Re-renders UI directly from `AllTechnicianApp` state each frame, guaranteeing instant, zero-desync switching of Dark/Light themes, VI/EN languages, and live download progress across all 16 views.
2. **Async Message-Passing Pattern:** The main UI thread never blocks on I/O. Worker tasks spawn on `tokio::runtime::Runtime` and stream progress/logs back via `tokio::sync::mpsc::UnboundedChannel<AppEvent>`, triggering `ctx.request_repaint()`.
3. **Rust Ownership & Memory Safety:** Compile-time borrow checking eliminates null dereferences, data races across 8-thread downloads, and buffer overflows during native RAM testing and ISO sector serialization.

## 2.2. Domain-Specific Technical Background

- **UEFI/GPT vs. Legacy BIOS/MBR:** Detecting firmware mode (`GetFirmwareType`), partition tables, and configuring single-shot WinPE boot entries via `bcdedit /bootsequence`.
- **Unattended Windows Deployment:** Generating standards-compliant `autounattend.xml` across `windowsPE`, `specialize`, and `oobeSystem` passes, plus `SetupComplete.cmd` and Scheduled Tasks for post-install automation.
- **ISO 9660 Level 3 + Joliet + El Torito Dual-Boot:** Structuring 2048-byte logical sectors with Primary Volume Descriptor (`CD001`), El Torito Boot Record (`EL TORITO SPECIFICATION`), Joliet UCS-2BE Supplementary Volume Descriptor (`%/E`), Boot Catalog (BIOS `0x00` + UEFI `0xEF`), and multi-extent file records supporting >4 GB `install.wim` files.
- **Segmented HTTP Range Downloads:** Splitting large ISO payloads into up to 8 concurrent byte-range streams with atomic cancellation (`Arc<AtomicBool>`).

## 2.3. Input Data Analysis

| Input Group | Source | Format / Type | Purpose |
|---|---|---|---|
| Config & Catalogs | `branding.json`, `iso_catalog.json`, `software_catalog.json`, `optimizer_prefs.json`, `ui_prefs.json` | UTF-8 JSON (BOM-safe) | Bilingual 19-ISO & 44-app catalogs, 19 optimizer flags, UI theme/language prefs |
| User Parameters | Interactions across 16 views | `String`, `bool`, `usize`, `PathBuf` | Selected ISO/WIM/ESD, output paths, local account, split size, search filters |
| Live System Telemetry | Win32 API, PowerShell/WMI, DISM, `manage-bde`, `slmgr` | Typed Rust structs | Real-time hardware, SMART, RAM, partitions, BitLocker, printers, licenses |
| Installation Media | `.iso`/`.wim`/`.esd` files, HTTP/HTTPS/Drive/`fido://` URLs | Binary / URL strings | Source images for 1-Click Reinstall, Custom ISO Builder & USB Boot |

## 2.4. Processing Analysis

1. **Read-Only Diagnostics:** Asynchronous hardware, driver, disk SMART, RAM, partition, BitLocker, printer, USB, and license scanning.
2. **Script & XML Generation:** Dynamic generation of branch-specific `autounattend.xml` (Win 7 / 8.1 / 10 / 11), `Deploy-WinPE.cmd`, `AutoWin_Optimizer.ps1`, `AutoWin_InstallSoftwares.ps1`, and Office ODT XML.
3. **8-Thread Downloader:** Resolves direct URLs, Microsoft Fido links, Internet Archive items, and Google Drive links; streams progress to both the active ISO item and the Global Download Bar.
4. **Pure-Rust ISO Packaging (`iso_writer.rs`):** Streams directory trees and multi-gigabyte files using a 1 MB buffer into bootable BIOS+UEFI ISO images without external ADK tools.
5. **Hidden Process Execution (`process_runner.rs`):** Executes Windows tools with `CREATE_NO_WINDOW` and streams `stdout`/`stderr` line-by-line to the UI console.

## 2.5. Output Data Analysis

- **Real-Time UI State:** Top Bar 5 status pills, Global Download Bar, per-view interactive tables, and real-time Console Logs (`Copy` / `Clear`).
- **Generated Artifacts:** `Config/ui_prefs.json`, `Config/optimizer_prefs.json`, `DryRun_Staging/Session_*/autounattend.xml`, `Deploy-WinPE.cmd`, and PowerShell automation scripts.
- **Downloaded & Packaged Files:** Downloaded `.iso` files, offline software installers, Robocopy backups (`AllTech_Backup_*`), exported `.inf` drivers, and bootable Custom `.iso` images.

---

# CHAPTER 3. SYSTEM REQUIREMENTS ANALYSIS

## 3.1. Problem Statement

Windows technicians require a lightweight, portable, standalone desktop application that immediately surfaces critical hardware blockers (UEFI/MBR, TPM 2.0, BitLocker encryption, NVMe/Intel RST-VMD drivers), downloads Windows ISOs reliably with persistent cross-page progress visibility, automates safe Windows reinstallation (with Dry-Run preview), optimizes & installs software/Office, backs up user data, and resolves common Windows/printer/license issues — all in both Vietnamese and English with Dark/Light theming.

## 3.2. Stakeholders

| Stakeholder | Role | Key Expectations |
|---|---|---|
| **PC Repair Technician (Primary User)** | Daily hands-on operator | Fast 1-click workflows, low RAM usage, transparent logs, zero data loss |
| **Enterprise IT Support** | Fleet provisioning & maintenance | Unattended deployment, editable JSON catalogs, LAN printer share fixes |
| **End Customer** | PC owner | Safe data backup, clean bloatware-free Windows installation |
| **Maintainer / Developer** | Codebase owner | Clean 4-layer Rust architecture, automated regression tests |

## 3.3. Context Diagram

```mermaid
flowchart LR
    Tech["Technician / IT Support"]
    OS["Windows OS\n(Win32, DISM, PowerShell, BCD, Robocopy)"]
    Net["Remote Servers & CDNs\n(Microsoft CDN, Archive.org, MS Catalog)"]
    Storage["Local Storage\n(Disks, USB Flash, Config/Data JSON)"]

    App["AllTechnician System\n(Rust Native Desktop)"]

    Tech -- "Commands, parameters,\nTheme & Language" --> App
    App -- "16 UI screens, status pills,\nLive Console & Download Bar" --> Tech

    App -- "Diagnostics, repairs,\nsetup, partitions, BitLocker" --> OS
    OS -- "Hardware telemetry,\nstdout/stderr, exit codes" --> App

    App -- "8-thread HTTP Range,\nMirror probe, Driver search" --> Net
    Net -- "ISO streams, installers,\nCatalog results" --> App

    App -- "JSON prefs, backups,\nUSB Boot & Custom ISO" --> Storage
    Storage -- "Catalogs, ISO/WIM files,\nUser folders" --> App
```

## 3.4. Software Requirements Specification (SRS)

### 3.4.1. Functional Requirements

| ID | Module | Requirement |
|---|---|---|
| FR-01 | Hardware Monitoring | Auto-scan OS, CPU, RAM, UEFI/GPT, TPM 2.0, BitLocker & Storage Drivers on startup; display on Top Bar & Dashboard |
| FR-02 | 1-Click Reinstall (BFOS) | Inspect ISO/WIM/ESD editions, generate `autounattend.xml` (with Win 11 bypass & local account), execute in Dry-Run or Real Mode |
| FR-03 | ISO Catalog & Links | Filter/search 19 bilingual ISOs, probe mirrors, download via 8 threads, isolate progress to active ISO & mirror on Global Download Bar |
| FR-04 | Optimizer & Software | Configure/save 19 Windows tweaks; search, install, or download offline 44 bilingual software packages |
| FR-05 | Office Toolkit | Download & install Office via official MS CDN ODT, inspect licenses, run QuickRepair/Icon/Crack cleanup |
| FR-06 | Custom ISO Builder | Export edition, inject INF drivers/unattend/scripts, and package into bootable BIOS+UEFI ISO via built-in Pure-Rust ISO Writer |
| FR-07 | Driver Manager | Scan PnP devices, filter missing/error drivers, query MS Update Catalog, backup/install INF drivers |
| FR-08 | Hardware Health & Cleanup | Monitor/purge RAM via Win32, run quick RAM test, inspect disk SMART & RAM sticks, clean 7 junk categories |
| FR-09 | Windows Repair (24 Tasks) | Search/filter and execute 24 bilingual 1-click system, network, Store, audio, USB Token & bloatware fixes |
| FR-10 | Backup & Restore | Back up/restore 8 user folders via 8-thread Robocopy and create System Restore Points |
| FR-11 | Disk, Printer, USB, License, BitLocker | Split/extend/delete partitions (protecting `C:`); manage 41 printer drivers & LAN fixes; build USB Boot; inspect/clean KMS; decrypt BitLocker |
| FR-12 | Settings, Theme, i18n & About | Persist Dark/Light mode, VI/EN language, Dry-Run toggle, default ISO folder & display Author/License/Contact info |

### 3.4.2. Non-Functional Requirements

| ID | Criterion | Target Metric |
|---|---|---|
| NFR-01 | Performance & Footprint | Standalone `.exe` < 15 MB (actual: **12.11 MB**), < 1s cold startup, non-blocking UI |
| NFR-02 | Safety & Privilege | Release UAC `requireAdministrator` manifest, default `DRY-RUN`, strict `C:` & non-USB guards |
| NFR-03 | Usability & Layout | Clipped 2-pane layout (`14px` gutter), zero widget overlap, zero vertical whitespace stretch, min `1080×680` |
| NFR-04 | Maintainability | 4-layer separation (`config`, `models`, `services`, `ui`), BOM-safe external JSON overrides |
| NFR-05 | Testability | Automated safe `cargo test` suite (19 tests) runnable without elevation |

## 3.5. Scope & Constraints

- **Target OS:** Windows 10 / Windows 11 (x64). Deep system operations require **Administrator** privileges.
- **Network:** Required for ISO/Software/Office downloads and MS Catalog search; all local diagnostics, repairs, backups, partitioning, Custom ISO packaging, and BitLocker tools work fully offline.
- **Standalone Custom ISO Packaging:** Uses the built-in Pure-Rust ISO 9660 Level 3 + Joliet + El Torito Dual-Boot writer (`src/services/iso_writer.rs`), eliminating external Windows ADK / `oscdimg.exe` requirements.

---

# CHAPTER 4. SYSTEM SPECIFICATION & DESIGN

## 4.1. Use Case Diagram

```mermaid
flowchart LR
    Tech(["Technician"])

    subgraph AllTechnician["AllTechnician System"]
        UC1["UC01: Scan & view hardware telemetry"]
        UC2["UC02: Download ISOs (8 threads) & custom URLs"]
        UC3["UC03: 1-Click Windows Reinstall (Dry-Run / Real)"]
        UC4["UC04: Windows Optimizer & 44-App Installer"]
        UC5["UC05: Microsoft Office Install & Repair"]
        UC6["UC06: Pure-Rust Custom ISO Builder"]
        UC7["UC07: Driver Scan, Backup & Install"]
        UC8["UC08: Disk SMART, RAM Test & Smart Cleanup"]
        UC9["UC09: Run 24 Windows Repair Tasks"]
        UC10["UC10: Robocopy User Backup & Restore"]
        UC11["UC11: Partition / USB Boot / BitLocker Tools"]
        UC12["UC12: Printer LAN Fix & License/KMS Cleaner"]
        UC13["UC13: Configure Theme, VI/EN & About"]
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

## 4.2. Activity Diagram

Workflow for **1-Click Windows Reinstall (BFOS)** with safety validation:

```mermaid
flowchart TD
    Start(["Start"]) --> PickISO["Select ISO / WIM / ESD file"]
    PickISO --> Inspect["Inspect Windows editions\n(DISM /Get-WimInfo)"]
    Inspect --> Configure["Configure Edition, Local Account,\nWin 11 Bypass, Optimizer & Apps"]
    Configure --> IsDry{"DRY-RUN mode\nenabled?"}

    IsDry -- "Yes (Safe)" --> DryStage["Create DryRun_Staging folder\nGenerate autounattend.xml, Deploy-WinPE.cmd\nand post-install scripts"]
    DryStage --> Done["Display console log & completion dialog"]

    IsDry -- "No (Real Mode)" --> IsAdmin{"Administrator\nprivileges?"}
    IsAdmin -- "No" --> Warn["Show Admin required dialog"]
    Warn --> End(["End"])

    IsAdmin -- "Yes" --> PrepBFOS["Prepare AUTOWIN_BFOS staging volume\n(Auto-split from C: if single drive)"]
    PrepBFOS --> Inject["Copy image, write autounattend.xml,\ninject Storage/VMD/NVMe drivers into boot.wim"]
    Inject --> SetBCD["Register single-shot BCD /bootsequence WinPE entry"]
    SetBCD --> Done
    Done --> End
```

## 4.3. Sequence Diagram

**8-Thread ISO Download & Persistent Global Download Bar:**

```mermaid
sequenceDiagram
    actor User as Technician
    participant UI as IsoCatalog View / Shell
    participant App as AllTechnicianApp
    participant RT as Tokio Async Runtime
    participant DL as 8-Thread Downloader

    User->>UI: Select ISO & click "Download ISO (8 Threads)"
    UI->>App: start_download(url, file_name, item_id, title)
    App->>App: Set iso_dl_target_id & global_dl (active=true)
    App->>RT: spawn(download_file)
    RT->>DL: HTTP HEAD + 8 parallel Range requests

    loop While downloading
        DL-->>App: AppEvent::DownloadProgress(percent, speed, status)
        App->>UI: Update ProgressBar ONLY on target ISO\n& update Global Download Bar below Top Bar
        User->>UI: Navigate to another screen (e.g. Windows Repair)
        UI-->>User: Global Download Bar stays visible continuously
    end

    alt Download succeeds
        DL-->>App: AppEvent::DownloadFinished(Ok(path))
        App->>UI: Mark 100% complete, pre-fill Reinstall ISO & show popup
    else Cancelled or Error
        User->>UI: Click "Cancel" (in ISO card or Global Bar)
        UI->>DL: Set AtomicBool cancel = true
        DL-->>App: AppEvent::DownloadFinished(Err(reason))
        App->>UI: Clear active download & notify user
    end
```

## 4.4. State Diagram

Lifecycle of `GlobalDownloadState`:

```mermaid
stateDiagram-v2
    [*] --> Idle: App startup (global_dl = None)
    Idle --> Active: Start ISO / Software / Office download
    Active --> Active: Receive DownloadProgress / LogLine
    Active --> Completed: Download succeeded (finished = true, 100%)
    Active --> Failed: Network error or user cancelled (failed = true)
    Completed --> Idle: User clicks Dismiss (✕)
    Failed --> Idle: User clicks Dismiss (✕)
    Completed --> Active: Start new download
    Failed --> Active: Start new download
```

## 4.5. Class Diagram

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
        +String summary
        +String summary_en
        +Vec~String~ highlights
        +Vec~String~ highlights_en
        +Vec~IsoMirror~ mirrors
    }

    AllTechnicianApp *-- CatalogStore
    AllTechnicianApp *-- HardwareInfo
    AllTechnicianApp *-- GlobalDownloadState
    AllTechnicianApp o-- IsoCatalogItem
```

## 4.6. Data Model & Data Dictionary

AllTechnician uses a **BOM-Safe File-Based JSON Data Store** (`CatalogStore`) with embedded defaults (`include_str!`) and optional external overrides in `Config/` and `Data/`.

```mermaid
erDiagram
    ISO_CATALOG_ITEM ||--|{ ISO_MIRROR : "has mirrors"
    UI_PREFS {
        string language "vi | en"
        bool dark_mode "true | false"
        bool dry_run_mode "true | false"
    }
    ISO_CATALOG_ITEM {
        string id PK
        string title
        string badge_en
        string summary_en
        string architecture
        string size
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
        string category_en
        string description_en
        string winget_id
        string direct_url
        bool is_selected
    }
    BRANDING_CONFIG {
        string app_title
        string author
        string github
        string hotline
        string email
    }
```

### Data Dictionary

| Entity / Struct | File Path | Key Fields |
|---|---|---|
| `UiPrefs` | `Config/ui_prefs.json` | `language` (`Vi`/`En`), `dark_mode`, `dry_run_mode` |
| `BrandingConfig` | `Config/branding.json` | `appTitle`, `author` (`Tuấn Minh`), `github`, `hotline`, `email` |
| `OptimizerOptions` | `Config/optimizer_prefs.json` | 19 boolean flags for Windows Registry/System tweaks |
| `IsoCatalogItem` | `Data/iso_catalog.json` | `id`, `title`, `badge`/`badgeEn`, `summary`/`summaryEn`, `highlights`/`highlightsEn`, `mirrors[]` (19 bilingual ISOs) |
| `SoftwareItem` | `Data/software_catalog.json` | `id`, `name`, `category`/`categoryEn`, `description`/`descriptionEn`, `wingetId`, `directUrl`, `isSelected` (44 bilingual apps) |
| `RepairTaskMeta` | Static array in `windows_repair.rs` | `key`, `category`/`category_en`, `title`/`title_en`, `description`/`description_en` (24 tasks) |

---

# CHAPTER 5. UI DESIGN, TESTING & EVALUATION

## 5.1. Overall UI Prototype Architecture

The interface follows a **4-Zone App Shell**:
1. **Accent Top Status Bar (`54px`):** Distinct accent background (Dark `#16223A`, Light `#1B365D`) with 5 uniform `28px` status pills (`UEFI·GPT·RAM`, `TPM`, `BitLocker`, `Storage`, `DRY-RUN`) plus right-aligned `☀ Light / 🌙 Dark`, `🌐 VI / EN`, and `⚙ Settings`.
2. **Global Download Bar (`38px`, auto-hidden when idle):** Appears directly below the Top Bar during any ISO/Software/Office download with live progress, quick jump (`↗ Open`), cancel (`⏹ Cancel`), and dismiss (`✕`).
3. **Left Sidebar (`228px`):** Grouped into **WINDOWS SETUP** (6 screens) and **TECHNICIAN TOOLKIT** (9 screens) with an Administrator status footer button.
4. **Central Content Panel:** Renders the active screen using shared layout primitives (`split_two_pane`, `equal_grid_row`, `card`, `uniform_card`, `path_picker_row`, `action_item_card`, `console_panel_i18n`).

## 5.2. Core Feature Design

All 16 views share consistent interaction patterns:
- **Setup Views:** Dashboard KPI cards, 1-Click Reinstall with script preview, ISO Catalog with per-ISO isolated progress + `⬇ xx%` badges, Optimizer & Software two-tab layout, Office ODT configurator, and Custom ISO Builder.
- **Toolkit Views:** Left scrollable controls paired with a fixed-height right-side real-time Console Log across Driver Manager, Hardware Health, Windows Repair (24 tasks), Backup & Restore (8 folders), Partition Manager, Printer Toolkit (41 drivers), USB Boot, License Cleaner, and BitLocker.
- **Settings & About View:** 3 balanced 2-column rows covering Theme, Language, Dry-Run, Default ISO Folder, System Summary, and the dedicated **About** card (Tuấn Minh, MIT License, GitHub, Hotline, Email with quick action buttons).

## 5.3. Data Model & Simulated Storage Mechanism

- **Dual-Layer BOM-Safe Persistence:** Reads external `Config/` & `Data/` JSON files first (stripping any leading UTF-8 BOM `\u{feff}`), falling back automatically to embedded binary JSONs for single-file portability.
- **Dry-Run Staging Simulation:** Writes full `autounattend.xml`, `Deploy-WinPE.cmd`, and post-install scripts into `DryRun_Staging/Session_<timestamp>/` without modifying real partitions or BCD entries.

## 5.4. Notification & Logging Mechanism

- **Real-Time Console Panel (`console_panel_i18n`):** Auto-scrolling monospace console capped at 2,000 lines with `📋 Copy` and `🗑 Clear` buttons.
- **Global Download Monitor Bar:** Cross-page live tracking for ISO, Software, and Office downloads.
- **Modal Dialogs (`src/ui/dialogs.rs`):** 6 bilingual modal dialogs (Completion/Error Message, Script Preview, Win 11 TPM Bypass, Intel RST/VMD, LAN Printer Credentials, Local UNC Port).

## 5.5. UI Design Principles & Screen Organization

1. **Centralized Theme Tokens (`ThemePalette`):** 100% palette-driven Dark and Light modes with zero hardcoded surface colors in views.
2. **Zero Overlap & Zero Whitespace Stretch:** Strict `clip_rect` in `split_two_pane` and bounded `allocate_ui_with_layout(..., Layout::right_to_left(Align::Min/Center))` in all action cards and path pickers.
3. **Full Bilingual Coverage (`VI / EN`):** Every UI string, dialog, console placeholder, 24 repair tasks, 19 ISOs, and 44 software descriptions switch cleanly between Vietnamese and English.

## 5.10. UI Prototype Testing & Evaluation

See [TEST_CASES_EN.md](TEST_CASES_EN.md) for the complete test matrix:
- **Automated Test Suite (`src/tests.rs`):** 19 automated tests covering catalog loading, bilingual JSON completeness, Theme/i18n prefs, Win32 RAM, live hardware scan, `autounattend.xml` (Win 7/8.1/11), Dry-Run reinstall, 24 repair tasks, Robocopy temp backup, PnP drivers (166 devices), Disk SMART & 32 MB RAM test, partitions, BitLocker, 41 printer drivers, USB scan, Windows/Office licenses, and Pure-Rust Bootable ISO generation.
- **Release Binary Verification:** Compiles cleanly with `0` errors and `0` warnings into standalone `AllTechnician.exe` (**12.11 MB**).

---

# CHAPTER 6. CONCLUSION & FUTURE WORK

## 6.1. Achievements

- Delivered a fast, standalone, ~12 MB **Rust Native** technician suite with zero runtime dependencies.
- Implemented all **16 screens**, **18 core services**, **19 bilingual ISOs**, **44 bilingual softwares**, **24 bilingual repair tasks**, **41 printer drivers**, and a **Pure-Rust ISO 9660 + Joliet + El Torito Dual-Boot ISO Writer**.
- Achieved polished **Dark/Light theming**, **100% VI/EN localization**, a **distinct accent Top Bar** with live TPM/BitLocker/Storage badges, a **Global Download Bar**, and a dedicated **About** section under **MIT License (Tuấn Minh)**.

## 6.2. Limitations

- Deep destructive disk/partition operations (Real-Mode Windows Reinstall, live partition split/delete, physical USB formatting) require an isolated Virtual Machine (VM) or physical USB flash drive for full end-to-end regression testing.

## 6.3. Future Directions

1. **Multi-Download Queue & SHA-256 Verification:** Support concurrent queued downloads, pause/resume, and automatic SHA-256 checksum verification.
2. **Remote Catalog Sync:** Auto-refresh ISO mirrors and software catalog entries from a remote GitHub/JSON endpoint.
3. **Technician Report Export:** Export machine diagnostics (Hardware, SMART, RAM, Drivers, Licenses) to printable HTML/PDF reports for customers.
