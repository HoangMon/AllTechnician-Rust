# AllTechnician `v1.0.0`

> **All-in-One Windows Technician Toolkit — Rebuilt Natively in Rust**  
> **Ultra-Lightweight (~12.04 MB · Single Standalone `.exe`) · Instant Startup on PCs, Virtual Machines (VM) & Windows ARM64**

---

## Highlights in `v1.0.0`

- **100% Native Rust Implementation:** Compiles into a single standalone `AllTechnician.exe` (~12.04 MB) with zero `.NET 8.0 Runtime` and zero `WebView2` dependencies.
- **Modern Minimalist Interface (Dark / Light) & Smooth Transitions:**
  - High-contrast **Graphite Dark** and crisp **Alabaster Light** palettes with a unified lightning-bolt icon across `.exe`, Titlebar, Taskbar, and Top Bar.
  - Clean Top Bar featuring 4 read-only hardware status badges (`UEFI · GPT · RAM`, `TPM`, `BitLocker`, `Storage`) matched pixel-for-pixel with the **`DRY-RUN / REAL MODE`** toggle, plus **`Light / Dark`**, **`VI / EN`**, and **`Settings`**.
  - Sidebar organized into **3 clear workflow groups** with instant tool search, a crisp `3 px` active accent bar, and smooth **`180 ms` page transitions**.
  - **Persistent Global Download Monitor Bar** pinned beneath the Top Bar to track download speed and percentage continuously across any screen.
- **Fast Startup & Broad Compatibility on VMs & Windows ARM64:**
  - Auto-detects VMware / VirtualBox / Hyper-V / QEMU / Parallels / ARM64 and uses a **3-tier graphics fallback** (`OpenGL Glow` ↔ `WGPU DX12` → `Software Rendering`), avoiding Vulkan ICD hangs.
  - Instant `< 5 ms` Win32 hardware detection on Frame 1, lightweight font loading (skipping the 11 MB color emoji font), and background folder size scanning.
- **100% Bilingual (Vietnamese / English):** Full VI/EN support across all 16 screens, dialogs, 24 Windows Repair tasks, 19 Windows ISOs, and 44 software packages.
- **Safety-First Guardrails:** Bilingual confirmation dialogs protect switching to **`REAL MODE`** and every high-impact Windows, disk, USB, BitLocker, and KMS operation.
- **Pure-Rust Bootable Custom ISO Builder (`iso_writer.rs`):** ISO 9660 Level 3 (>4 GB) + Joliet + El Torito Dual-Boot (BIOS & UEFI) with zero dependency on `oscdimg.exe`.
- **Two-Way BitLocker Manager:** Supports **Enabling BitLocker** (auto-generating a 48-digit Recovery Password), **Decrypting/Disabling**, and **Exporting Recovery Keys**.

---

## Complete 16-Screen Feature Suite

### Group 1 — Deployment & Setup
1. **Overview (`Dashboard`)** — Command center with 4 KPI cards, categorized quick-launch tabs for all tools, and live local storage usage bars.
2. **1-Click Reinstall (`Reinstall`)** — Deploy Windows directly from local disk via WinPE (BFOS), inspect ISO/WIM/ESD editions, generate `autounattend.xml` (Win 7/8.1/10/11), TPM 2.0 bypass, safe **Dry-Run** & **Real Mode**.
3. **ISO Catalog & Direct Links (`IsoCatalog`)** — 19 official & lightweight Windows ISOs (Win 10/11 LTSC, Retail, Tiny10/11, Win 7/8.1, Server) with an 8-thread HTTP Range downloader and per-ISO progress isolation.
4. **Optimizer & Software (`OptimizerSoftware`)** — 19 Windows Optimizer tweaks + silent batch installer & offline downloader for 44 essential apps (Winget / Direct URL / Portable ZIP).
5. **Office Toolkit (`OfficeToolkit`)** — Download & install official Microsoft Office 2019/2021/2024/365 from MS CDN (ODT), optional Project/Visio, QuickRepair, icon fix & license inspection.
6. **Custom ISO Builder (`CustomIso`)** — 7-step Custom ISO workflow (DISM Export/Mount/Add-Driver/Unattend/Scripts + built-in Pure-Rust ISO Writer).

### Group 2 — Hardware & Storage
7. **Driver Manager (`DriverManager`)** — Scan missing/broken PnP drivers, install WHQL updates via Windows Update, backup/restore INF drivers & search Microsoft Update Catalog.
8. **Disk · RAM & Cleanup (`HardwareHealth`)** — S.M.A.R.T disk health, CHKDSK `/scan`, native Win32 Standby RAM purge, physical RAM module info, 4-pattern RAM stress test & 7-category smart cleanup.
9. **Partition Manager (`PartitionManager`)** — Safely split partitions (enforcing a 35 GB floor on `C:`), extend into unallocated space, delete data partitions & disable Hibernation.
10. **USB Boot Creator (`UsbBoot`)** — Create Windows Boot USBs (GPT/FAT32 auto-splitting `install.wim > 4 GB` or MBR/NTFS) & dual-partition WinPE rescue USBs with hidden `0x1C` boot.
11. **BitLocker Manager (`BitLocker`)** — Scan encryption status, **Enable BitLocker**, **Decrypt/Disable**, and export Recovery Keys (`.txt`).

### Group 3 — Repair & Support
12. **Windows Repair (`WindowsRepair`)** — 24 bilingual one-click fixes (network/DNS, Firewall, Store, audio, USB Token TLS 1.2, SFC/DISM, 360/WPS/Opera removal, IFEO blocking, `Windows.old` cleanup...).
13. **Backup & Restore (`BackupRestore`)** — Fast backup & restore of 8 user folders + Chrome/Edge Bookmarks via `robocopy /MT:8` & System Restore Point creation.
14. **Printer & LAN Share (`PrinterToolkit`)** — 6-step fix for `0x0000011b` / `0x00000709` / `0x00000040` / `0x00000bcb`, Canon LBP 2900/3000 CAPT repair, Local UNC Ports & 41 official printer vendor driver links.
15. **License & KMS Clean (`LicenseClean`)** — Read BIOS OEM keys, activate OEM keys & deep-clean KMS / Crack / Ohook traces.
16. **Settings & About (`Settings`)** — Switch Dark/Light theme, VI/EN language, Dry-Run mode, default ISO folder & view Author/License details.

---

## Requirements & Building from Source

- **OS:** Windows 10 / 11 (x64 · compatible with PCs, VMs & Windows ARM64)
- **Toolchain:** [Rust (`x86_64-pc-windows-msvc`)](https://rustup.rs/)

```powershell
# Run 19 safe automated tests (read-only / Dry-Run)
cargo test -- --nocapture --test-threads=1

# Build optimized Release binary
cargo build --release
```

The compiled executable is placed at: `target\release\AllTechnician.exe`

---

## Documentation & Test Cases

- Overview & Introduction: [docs/INTRO.md](docs/INTRO.md)
- System Specification & Design (EN / VI): [docs/DOCUMENTATION_EN.md](docs/DOCUMENTATION_EN.md) · [docs/DOCUMENTATION_VI.md](docs/DOCUMENTATION_VI.md)
- Test Cases & Verification (EN / VI): [docs/TEST_CASES_EN.md](docs/TEST_CASES_EN.md) · [docs/TEST_CASES_VI.md](docs/TEST_CASES_VI.md)
- Source Code Structure: [CAU_TRUC_CODE.md](CAU_TRUC_CODE.md)

---

## License & Contact

- **License:** MIT License — Copyright © 2026 **Tuấn Minh** (see [LICENSE](LICENSE))
- **GitHub:** https://github.com/HoangMon
- **Hotline:** `0336259175`
- **Email:** `Pigger0512@gmail.com`
