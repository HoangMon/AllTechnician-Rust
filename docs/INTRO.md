# AllTechnician `v1.0.0` — All-in-One Windows Technician Toolkit

> **Lightweight · Fast · Safe · Single Standalone `.exe` (~12.04 MB)**  
> Built natively in **Rust** (`eframe / egui + Tokio + Win32 API`) — zero `.NET Runtime`, zero `WebView2`, instant cold startup across physical PCs, Virtual Machines (VMware, VirtualBox, Hyper-V, Parallels, QEMU), and Windows ARM64 devices.

---

## 1. What is AllTechnician?

**AllTechnician** consolidates every tool that PC repair technicians, IT support teams, and power users need for **deploying, optimizing, maintaining, and rescuing Windows**.

Instead of carrying dozens of fragmented utilities (Rufus, WinToHDD, CrystalDiskInfo, DISM++, Office Tool Plus, network/printer repair scripts, KMS cleaners...), everything is unified inside a **single standalone executable `AllTechnician.exe`** featuring a **Modern Minimalist** interface with instant **Dark / Light Mode** and **100% Vietnamese / English** localization.

---

## 2. Key Highlights

- **Ultra-Lightweight & Instant Startup on PC, VM & ARM64:** Compiled natively to ~12.04 MB with automatic VM/ARM64 detection, a **3-tier graphics fallback** (`OpenGL Glow` ↔ `WGPU DX12` → `Software Rendering`), and `< 5 ms` Win32 hardware detection on the very first frame.
- **Modern Minimalist Interface & Smooth Transitions:**
  - Unified lightning-bolt icon across `.exe`, Titlebar, Taskbar, and Top Bar; comfortable **Graphite Dark** and crisp **Alabaster Light** palettes.
  - Clean Top Bar featuring 4 read-only hardware status badges (`UEFI · GPT · RAM`, `TPM 2.0`, `BitLocker`, `Storage`) matched pixel-for-pixel with the **`DRY-RUN / REAL MODE`** toggle.
  - Sidebar organized into **3 clear workflow groups** with instant tool search and smooth **`180 ms` page transitions**; Dashboard includes category tabs (`All · Deployment · Hardware & Disk · Repair & Support`) and live storage usage bars.
  - **Persistent Global Download Monitor Bar** pinned below the Top Bar so you can track speed and percentage continuously from any screen.
- **Safety-First Guardrails:**
  - Defaults to safe **`DRY-RUN`** mode for 1-Click Windows Reinstall so you can inspect generated scripts without touching disks or BCD.
  - Bilingual **Confirmation Dialogs** protect switching to **`REAL MODE`** and every high-impact Windows, partition, USB, BitLocker, and KMS operation.
  - Strictly protects the system drive `C:` and limits USB Boot targets exclusively to Removable USB flash drives.
- **100% Bilingual (VI / EN):** Full English & Vietnamese coverage across all 16 screens, modal dialogs, 24 Windows Repair tasks, 19 Windows ISOs, and 44 software packages.

---

## 3. Complete 16-Screen Feature Suite

### Group 1 — Deployment & Setup
| # | Screen | Summary |
|---|---|---|
| 1 | **Overview (`Dashboard`)** | Instant OS, CPU, RAM, UEFI/GPT, TPM 2.0, BitLocker & Storage KPIs, categorized quick-launch grid, and live drive capacity bars |
| 2 | **1-Click Reinstall (`BFOS`)** | Deploy Windows ISO/WIM/ESD directly from disk via WinPE without a USB, auto-generate `autounattend.xml` (Win 7/8.1/10/11), TPM 2.0 bypass & Local Account |
| 3 | **ISO Catalog & Direct Links** | 19 official & lightweight Windows ISOs (Win 10/11 LTSC, Retail, Tiny10/11, Win 7/8.1, Server) with an 8-thread HTTP Range downloader |
| 4 | **Optimizer & Software** | 19 Windows performance/privacy tweaks + silent batch installer & offline downloader for 44 essential apps (Winget / Direct URL / Portable ZIP) |
| 5 | **Office Toolkit (`ODT`)** | Download & install official Microsoft Office 2019/2021/2024/365 from MS CDN with optional Project/Visio, QuickRepair & license inspection |
| 6 | **Custom ISO Builder** | Export selected Windows edition, inject INF drivers, `autounattend.xml` & scripts, then package into a bootable BIOS+UEFI `.iso` via the built-in **Pure-Rust ISO Writer** (no `oscdimg.exe` required) |

### Group 2 — Hardware & Storage
| # | Screen | Summary |
|---|---|---|
| 7 | **Driver Manager** | Scan missing/broken PnP drivers, install WHQL updates via Windows Update, backup/restore INF drivers & search Microsoft Update Catalog |
| 8 | **Disk · RAM & Cleanup** | Read S.M.A.R.T disk health, purge Standby RAM via native Win32 API, run 4-pattern RAM stress test & clean 7 safe junk categories |
| 9 | **Partition Manager** | Safely split `C:` (enforcing a 35 GB floor), extend into unallocated space, delete data partitions & disable Hibernation |
| 10 | **USB Boot Creator** | Build Windows Boot USBs (GPT/FAT32 with automatic `install.wim > 4 GB` splitting or MBR/NTFS) & dual-partition WinPE rescue USBs with hidden `0x1C` boot |
| 11 | **BitLocker Manager** | Scan encryption status, **Enable BitLocker** (auto-generating a 48-digit Recovery Password), **Decrypt/Disable**, and export Recovery Keys (`.txt`) |

### Group 3 — Repair & Support
| # | Screen | Summary |
|---|---|---|
| 12 | **Windows Repair (24 Tasks)** | One-click fixes for networking/DNS, Firewall, Store, audio, USB Token TLS 1.2, SFC/DISM, 360/WPS/Opera removal, IFEO blocking & `Windows.old` cleanup |
| 13 | **Backup & Restore** | High-speed backup & restore of 8 user folders + Chrome/Edge Bookmarks using **8-thread Robocopy (`/MT:8`)** & System Restore Points |
| 14 | **Printer & LAN Share** | 6-step fix for `0x0000011b` / `0x00000709` / `0x00000bcb`, Canon LBP 2900/3000 CAPT repair, Local UNC Ports & 41 official printer vendor driver links |
| 15 | **License & KMS Clean** | Read BIOS OEM keys, inspect Windows/Office activation & deep-clean KMS / Crack / Ohook traces |
| 16 | **Settings & About** | Switch Dark/Light mode, VI/EN language, Dry-Run toggle, default ISO folder & view Author/License info |

---

## 4. Requirements & Building from Source

- **OS:** Windows 10 / Windows 11 (64-bit · compatible with PCs, VMs & Windows ARM64).
- **Quick Start:** Download and run `AllTechnician.exe` directly (Release builds automatically request Administrator elevation for full system tooling).
- **Build & Test from Source:**
  ```powershell
  # Run 19 safe automated tests (read-only / Dry-Run)
  cargo test -- --nocapture --test-threads=1

  # Build optimized Release binary
  cargo build --release
  ```

---

## 5. Related Documentation

- System Specification & Design (English): [DOCUMENTATION_EN.md](DOCUMENTATION_EN.md)
- System Specification & Design (Vietnamese): [DOCUMENTATION_VI.md](DOCUMENTATION_VI.md)
- Test Cases & Verification (English): [TEST_CASES_EN.md](TEST_CASES_EN.md)
- Test Cases & Verification (Vietnamese): [TEST_CASES_VI.md](TEST_CASES_VI.md)

---

## 6. License & Contact

- **License:** MIT License — Copyright © 2026 **Tuấn Minh** ([LICENSE](../LICENSE))
- **GitHub:** https://github.com/HoangMon/AllTechnician-Rust
- **Hotline:** `0336259175`
- **Email:** `Pigger0512@gmail.com`
