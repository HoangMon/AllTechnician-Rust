//! Công cụ Máy In & Share LAN:
//! - Sửa 6 bước lỗi Share máy in LAN (`0x0000011b`, `0x00000709`, `0x00000040`, `0x00000bcb`, SMB Guest).
//! - Sửa Canon LBP 2900/3000 CAPT, xóa hàng đợi Print Spooler, tạo Local Port UNC, tạo User `PrintShare`, cài lại Print to PDF.
//! - Quản lý máy in đã cài (Test Page, Đặt mặc định, Share LAN, Gỡ bỏ) & danh mục 41 dòng máy in phổ biến tại VN.

use std::time::Duration;

use crate::models::{InstalledPrinterInfo, PrinterDriverEntry};
use crate::services::process_runner;

pub async fn get_installed_printers() -> Vec<InstalledPrinterInfo> {
    let ps = r#"
$def = (Get-CimInstance Win32_Printer -ErrorAction SilentlyContinue | Where-Object { $_.Default } | Select-Object -First 1).Name
$out = @()
Get-Printer -ErrorAction SilentlyContinue | Sort-Object Name | ForEach-Object {
    $isVirt = ($_.Name -match 'Fax|Print to PDF|XPS|OneNote') -or ($_.PortName -match 'PORTPROMPT:|SHRFAX:')
    $out += @{
        Name = [string]$_.Name
        DriverName = [string]$_.DriverName
        PortName = [string]$_.PortName
        Shared = [bool]$_.Shared
        ShareName = if ($_.ShareName) { [string]$_.ShareName } else { '' }
        IsDefault = ($_.Name -eq $def)
        IsVirtual = $isVirt
    }
}
$out | ConvertTo-Json -Compress -Depth 3
"#;
    let res = process_runner::run_powershell(ps, |_| {}, Duration::from_secs(15)).await;
    let Ok(val) = serde_json::from_str::<serde_json::Value>(res.stdout.trim()) else {
        return Vec::new();
    };
    let arr: Vec<&serde_json::Value> = if let Some(a) = val.as_array() {
        a.iter().collect()
    } else if val.is_object() {
        vec![&val]
    } else {
        Vec::new()
    };

    arr.into_iter()
        .filter_map(|v| {
            let name = v["Name"].as_str()?.to_string();
            Some(InstalledPrinterInfo {
                name,
                driver_name: v["DriverName"].as_str().unwrap_or("").to_string(),
                port_name: v["PortName"].as_str().unwrap_or("").to_string(),
                shared: v["Shared"].as_bool().unwrap_or(false),
                share_name: v["ShareName"].as_str().unwrap_or("").to_string(),
                is_default: v["IsDefault"].as_bool().unwrap_or(false),
                is_virtual: v["IsVirtual"].as_bool().unwrap_or(false),
            })
        })
        .collect()
}

pub async fn execute_printer_action<F>(action: &str, printer_name: &str, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let safe_ps = printer_name.replace('\'', "''");
    match action {
        "testpage" => {
            let r = process_runner::run_process("rundll32.exe", &["printui.dll,PrintUIEntry", "/k", "/n", printer_name], log, Duration::from_secs(20)).await;
            (r.success(), format!("✓ Đã gửi lệnh in trang thử tới '{}'", printer_name))
        }
        "setdefault" => {
            let r = process_runner::run_process("rundll32.exe", &["printui.dll,PrintUIEntry", "/y", "/n", printer_name], log, Duration::from_secs(20)).await;
            (r.success(), format!("✓ Đã đặt '{}' làm máy in mặc định!", printer_name))
        }
        "share" => {
            let share: String = printer_name
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .take(28)
                .collect();
            let share_name = if share.is_empty() { "SharedPrinter".to_string() } else { share };
            let ps = format!("Set-Printer -Name '{}' -Shared $true -ShareName '{}'", safe_ps, share_name);
            let r = process_runner::run_powershell(&ps, log, Duration::from_secs(20)).await;
            (r.success(), if r.success() { format!("✓ Đã bật Share LAN với tên '{}'", share_name) } else { format!("Lỗi Share: {}", r.stderr) })
        }
        "remove" => {
            let ps = format!("Remove-Printer -Name '{}'", safe_ps);
            let r = process_runner::run_powershell(&ps, log, Duration::from_secs(20)).await;
            (r.success(), if r.success() { format!("✓ Đã gỡ máy in '{}'", printer_name) } else { format!("Lỗi gỡ máy in: {}", r.stderr) })
        }
        _ => (false, "Hành động không hợp lệ.".into()),
    }
}

pub async fn fix_all_lan_printer_errors<F>(log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let ps = r#"
function Set-Dword($p, $n, $v) { if (-not (Test-Path $p)) { New-Item $p -Force | Out-Null }; Set-ItemProperty -Path $p -Name $n -Value $v -Type DWord -Force }
Write-Host "[1/6] Sua loi 0x0000011b (RpcAuthnLevelPrivacyEnabled=0)..."
Set-Dword 'HKLM:\SYSTEM\CurrentControlSet\Control\Print' 'RpcAuthnLevelPrivacyEnabled' 0
Write-Host "[2/6] Sua loi 0x00000709 & 0x00000040 (RPC Named Pipes)..."
Set-Dword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\Printers\RPC' 'RpcUseNamedPipeProtocol' 1
Set-Dword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\Printers\RPC' 'RpcProtocols' 7
Set-Dword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\Printers\RPC' 'RpcOverNamedPipes' 1
Write-Host "[3/6] Sua loi 0x00000bcb (PointAndPrint)..."
Set-Dword 'HKLM:\SOFTWARE\Policies\Microsoft\Windows NT\Printers\PointAndPrint' 'RestrictDriverInstallationToAdministrators' 0
Write-Host "[4/6] Bat SMB Guest & Blank Password LAN..."
Set-Dword 'HKLM:\SYSTEM\CurrentControlSet\Services\LanmanWorkstation\Parameters' 'AllowInsecureGuestAuth' 1
Set-Dword 'HKLM:\SYSTEM\CurrentControlSet\Control\Lsa' 'LimitBlankPasswordUse' 0
Write-Host "[5/6] Mo Firewall File and Printer Sharing & Network Discovery..."
netsh advfirewall firewall set rule group="File and Printer Sharing" new enable=Yes | Out-Null
netsh advfirewall firewall set rule group="Network Discovery" new enable=Yes | Out-Null
Write-Host "[6/6] Xoa hang doi Spooler & khoi dong lai dich vu in..."
Stop-Service -Name Spooler -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1
Remove-Item 'C:\Windows\System32\spool\PRINTERS\*' -Force -ErrorAction SilentlyContinue
Set-Service -Name Spooler -StartupType Automatic -ErrorAction SilentlyContinue
Start-Service -Name Spooler -ErrorAction SilentlyContinue
Write-Host "HOAN TAT SUA 6 BUOC LOI MAY IN LAN!"
"#;
    let r = process_runner::run_powershell(ps, log, Duration::from_secs(45)).await;
    (r.success(), if r.success() { "✓ Đã sửa trọn bộ lỗi Share Máy In LAN (0x11b, 0x709, 0x040, 0xbcb)!".into() } else { format!("Lỗi: {}", r.stderr) })
}

pub async fn clear_print_spooler_queue<F>(log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let ps = r#"
Stop-Service -Name Spooler -Force -ErrorAction SilentlyContinue
Remove-Item 'C:\Windows\System32\spool\PRINTERS\*' -Force -ErrorAction SilentlyContinue
Start-Service -Name Spooler -ErrorAction SilentlyContinue
Write-Host 'Da xoa sach lenh in ket & khoi dong lai Print Spooler!'
"#;
    let r = process_runner::run_powershell(ps, log, Duration::from_secs(30)).await;
    (r.success(), "✓ Đã xóa sạch hàng đợi in bị kẹt và khởi động lại Print Spooler!".into())
}

pub async fn fix_canon_capt_printer<F>(log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let ps = r#"
Stop-Service -Name Spooler -Force -ErrorAction SilentlyContinue
Stop-Process -Name 'CAP3SWK','CAP3MON','CNAB4SWK','CNAB4MON','CNAP2SWK' -Force -ErrorAction SilentlyContinue
Remove-Item 'C:\Windows\System32\spool\PRINTERS\*' -Force -ErrorAction SilentlyContinue
Get-Service | Where-Object { $_.Name -match 'CAPT|Canon' -or $_.DisplayName -match 'CAPT|Canon' } | ForEach-Object {
    Set-Service -Name $_.Name -StartupType Automatic -ErrorAction SilentlyContinue
    Restart-Service -Name $_.Name -Force -ErrorAction SilentlyContinue
    Write-Host "Da khoi dong lai: $($_.DisplayName)"
}
Set-Service -Name Spooler -StartupType Automatic -ErrorAction SilentlyContinue
Start-Service -Name Spooler -ErrorAction SilentlyContinue
Write-Host 'Hoan tat sua Canon LBP 2900/3000 CAPT!'
"#;
    let r = process_runner::run_powershell(ps, log, Duration::from_secs(45)).await;
    (r.success(), "✓ Đã sửa lỗi kẹt lệnh & khởi động lại dịch vụ Canon LBP 2900/3000 CAPT!".into())
}

pub async fn save_lan_credential<F>(server: &str, user: &str, pass: &str, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let srv = server.trim().trim_start_matches('\\');
    if srv.is_empty() || user.trim().is_empty() {
        return (false, "Vui lòng nhập đầy đủ IP/Tên máy chủ và Tên đăng nhập.".into());
    }
    let a1 = format!("/add:{}", srv);
    let a2 = format!("/user:{}", user.trim());
    let a3 = format!("/pass:{}", pass);
    let r = process_runner::run_process("cmdkey.exe", &[&a1, &a2, &a3], log, Duration::from_secs(15)).await;
    (r.success(), if r.success() { format!("✓ Đã lưu Credential LAN cho máy chủ '{}'!", srv) } else { format!("Lỗi cmdkey: {}", r.stderr) })
}

pub async fn create_local_port<F>(unc_path: &str, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let unc = unc_path.trim();
    if !unc.starts_with(r"\\") {
        return (false, r"Đường dẫn máy in phải bắt đầu bằng \\ (VD: \\192.168.1.10\Canon2900).".into());
    }
    let ps = format!("Add-PrinterPort -Name '{}'", unc.replace('\'', "''"));
    let r = process_runner::run_powershell(&ps, log, Duration::from_secs(20)).await;
    (r.success(), if r.success() { format!("✓ Đã tạo Local Port '{}' (vượt triệt để lỗi 0x11b/0x709)!", unc) } else { format!("Lỗi tạo cổng: {}", r.stderr) })
}

pub async fn create_print_share_user<F>(user: &str, pass: &str, log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let ps = format!(
        r#"net user "{u}" "{p}" /add /y; wmic useraccount where "Name='{u}'" set PasswordExpires=FALSE"#,
        u = user.trim(),
        p = pass
    );
    let r = process_runner::run_powershell(&ps, log, Duration::from_secs(20)).await;
    (r.success(), if r.success() { format!("✓ Đã tạo tài khoản '{}' không hết hạn mật khẩu!", user.trim()) } else { format!("Lỗi tạo User: {}", r.stderr) })
}

pub async fn reinstall_print_to_pdf<F>(mut log: F) -> (bool, String)
where
    F: FnMut(String) + Send,
{
    let _ = process_runner::run_process("DISM.exe", &["/Online", "/Disable-Feature", "/FeatureName:Printing-PrintToPDFServices-Features", "/NoRestart"], &mut log, Duration::from_secs(120)).await;
    let r = process_runner::run_process("DISM.exe", &["/Online", "/Enable-Feature", "/FeatureName:Printing-PrintToPDFServices-Features", "/NoRestart"], &mut log, Duration::from_secs(120)).await;
    (r.success(), if r.success() { "✓ Đã cài đặt lại Microsoft Print to PDF thành công!".into() } else { format!("Lỗi DISM: {}", r.stderr) })
}

pub fn get_printer_driver_database() -> Vec<PrinterDriverEntry> {
    let entries: &[(&str, &str, &str, &str, &str)] = &[
        ("Canon", "LBP 2900 / 2900B", "Laser Huyền Thoại", "Hỗ trợ Win 7/8/10/11 (x64 & x86) — Máy in văn phòng quốc dân VN", "https://vn.canon/vi/support/0100278201"),
        ("Canon", "LBP 3000 / 3050 / 3100B", "Laser CAPT", "Driver CAPT chính hãng Canon Việt Nam", "https://vn.canon/vi/support/0100278201"),
        ("Canon", "LBP 3300 / 3310", "Laser In 2 Mặt", "Driver CAPT chính hãng Canon Việt Nam (x64 & x86)", "https://vn.canon/vi/support/0100278201"),
        ("Canon", "LBP 6030 / 6030w / 6030B", "Laser / Wi-Fi", "Driver UFR II LT chính hãng Canon Việt Nam", "https://vn.canon/vi/support/models/imageCLASS%20LBP6030w"),
        ("Canon", "LBP 6230dn / 6200d", "Laser LAN 2 Mặt", "Driver UFR II LT chính hãng Canon", "https://vn.canon/vi/support/models/imageCLASS%20LBP6230dn"),
        ("Canon", "LBP 151dw / 223dw / 226dw / 233dw", "Laser Đời Mới", "Driver Generic Plus UFR II chính hãng Canon", "https://vn.canon/vi/support/models/imageCLASS%20LBP223dw"),
        ("Canon", "PIXMA G1010 / G2010 / G3010 / G2020", "In Phun Màu", "Trọn bộ Driver In & Scan Canon G-Series", "https://vn.canon/vi/support/models/PIXMA%20G2010"),
        ("Canon", "imageCLASS MF241d / MF244dw / MF3010", "Đa Năng Print+Scan", "Driver In & Scan chính hãng Canon", "https://vn.canon/vi/support/models/imageCLASS%20MF241d"),
        ("HP", "Universal Print Driver (PCL6 x64)", "Đa Dòng HP", "Tương thích hầu hết máy in HP LaserJet (1020/P1102/M12a/M402/M404...)", "https://support.hp.com/vn-en/drivers/hp-universal-print-driver-series-for-windows/4157320"),
        ("HP", "LaserJet 1020 / 1018 / 1005 / 1006", "Laser Cổ Điển", "Trang hỗ trợ tải chính hãng HP", "https://support.hp.com/vn-en/drivers/hp-laserjet-1020-printer-series/439423"),
        ("HP", "LaserJet P1102 / P1102w / P1109w", "Laser Phổ Biến", "Trang tải chính hãng HP Việt Nam", "https://support.hp.com/vn-en/drivers/hp-laserjet-pro-p1102-printer-series/4110394"),
        ("HP", "LaserJet Pro M12a / M12w / M15a", "Laser Văn Phòng", "Trang tải chính hãng HP", "https://support.hp.com/vn-en/drivers/hp-laserjet-pro-m12-printer-series/9365400"),
        ("HP", "LaserJet Pro M102a / M130a / M130fn", "Laser / Đa Năng", "Trang tải chính hãng HP", "https://support.hp.com/vn-en/drivers/hp-laserjet-pro-m102-printer-series/9365410"),
        ("HP", "LaserJet Pro 400 / M402 / M404dn / M428", "Laser Tốc Độ Cao", "Trang tải chính hãng HP", "https://support.hp.com/vn-en/drivers/hp-laserjet-pro-m404-m405-series/19202514"),
        ("HP", "Laser 107a / 107w / MFP 135a / 135w", "Laser Giá Rẻ", "Trang tải chính hãng HP", "https://support.hp.com/vn-en/drivers/hp-laser-100-printer-series/24494339"),
        ("HP", "Smart Tank 515 / 580 / Ink Tank 315 / 415", "In Phun Màu", "Driver In & Scan chính hãng HP", "https://support.hp.com/vn-en/drivers/hp-smart-tank-580-all-in-one-series/2101053973"),
        ("Brother", "HL-L2321D", "Laser 2 Mặt Quốc Dân", "Full Driver & Software chính hãng Brother VN", "https://support.brother.com/g/b/downloadtop.aspx?c=vn&lang=vi&prod=hll2321d_as"),
        ("Brother", "HL-L2366DW / HL-L2361DN", "Laser Wi-Fi/LAN", "Full Driver & Software chính hãng Brother VN", "https://support.brother.com/g/b/downloadtop.aspx?c=vn&lang=vi&prod=hll2366dw_as"),
        ("Brother", "HL-1201 / HL-1211W / DCP-1601 / 1616NW", "Laser Nhỏ Gọn", "Full Driver chính hãng Brother VN", "https://support.brother.com/g/b/downloadtop.aspx?c=vn&lang=vi&prod=hl1201_as"),
        ("Brother", "DCP-L2520D / MFC-L2701D / MFC-L2701DW", "Đa Năng Print+Scan", "Full Driver & Scan chính hãng Brother VN", "https://support.brother.com/g/b/downloadtop.aspx?c=vn&lang=vi&prod=dcpl2520d_as"),
        ("Brother", "DCP-T420W / T520W / T720DW / T820DW", "In Phun Màu", "Driver In & Scan chính hãng Brother VN", "https://support.brother.com/g/b/downloadtop.aspx?c=vn&lang=vi&prod=dcpt420w_all"),
        ("Epson", "EcoTank L3110 / L3210 / L3250 / L1210", "In Phun Màu", "Driver In & Scan chính hãng Epson VN", "https://www.epson.com.vn/Support/Printers/All-In-One/L-Series/Epson-L3210/s/SPT_C11CJ68501"),
        ("Epson", "L805 / L8050 / L1800 / L18050", "In Ảnh 6 Màu", "Driver chính hãng Epson VN", "https://www.epson.com.vn/Support/Printers/Single-Function-Inkjet-Printers/L-Series/Epson-L805/s/SPT_C11CE86501"),
        ("Epson", "LQ-310 / LQ-300+II / LX-310 (In Kim)", "In Kim Hóa Đơn", "Driver chính hãng Epson LQ-310", "https://www.epson.com.vn/Support/Printers/Impact-Printers/LQ-Series/Epson-LQ-310/s/SPT_C11CC25301"),
        ("Epson", "TM-T82 / TM-T82III / TM-T88V (In Bill POS)", "In Bill Nhiệt", "Driver máy in hóa đơn nhiệt Epson TM Series", "https://www.epson.com.vn/Support/Point-of-Sale/Thermal-Printers/TM-T82/s/SPT_C31CB10042"),
        ("Xprinter", "XP-58IIH / XP-N160II / XP-Q80I / XP-K200L", "In Bill K58/K80", "Driver chính hãng máy in hóa đơn nhiệt Xprinter", "https://www.xprintertech.com/drivers-2"),
        ("Xprinter", "XP-350B / XP-365B / XP-420B / XP-470B", "In Tem Shopee/TikTok", "Driver máy in tem nhãn vận đơn A6 / mã vạch Xprinter", "https://www.xprintertech.com/drivers-2"),
        ("Zywell", "ZY303 / ZY306 / ZY606 / ZY909 / ZY808", "In Bill & Tem Nhãn", "Trang tải driver chính hãng Zywell POS & Label", "https://www.zywell.com/download"),
        ("HPRT", "N41 / SL41 / SL42 / TP805 / TP808", "In Đơn Hàng / Bill", "Trang tải driver chính hãng HPRT", "https://www.hprt.com/Downloads"),
        ("TSC", "TE200 / TE244 / TE344 / TTP-244 Pro", "In Mã Vạch Công Nghiệp", "Driver chính hãng TSC Printronix", "https://www.tscprinters.com/EN/support"),
        ("Zebra", "ZD220 / ZD230 / GK420t / GT800 / ZT230", "In Mã Vạch Zebra", "Driver ZDesigner chính hãng Zebra", "https://www.zebra.com/us/en/support-downloads/printers.html"),
        ("Godex", "G500 / EZ1100 Plus / EZ120", "In Mã Vạch Godex", "Driver chính hãng Godex Seagull", "https://www.godexintl.com/downloads"),
        ("Bixolon", "SRP-350plusIII / SRP-330II / SLP-TX400", "In Bill / Tem POS", "Driver chính hãng Bixolon", "https://www.bixolon.com/download_center.php"),
        ("Ricoh", "Universal Print Driver PCL6 (MP / Aficio / IM)", "Photocopy Ricoh", "Dùng chung cho hầu hết máy Photo Ricoh MP/Aficio/IM", "https://support.ricoh.com/bb/html/dr_ut_e/rc3/model/p_i/p_i.htm"),
        ("Toshiba", "Universal Printer 2 (e-STUDIO)", "Photocopy Toshiba", "Driver dùng chung cho máy Photocopy Toshiba e-STUDIO", "https://business.toshiba.com/support/downloads/index.html"),
        ("Xerox", "DocuPrint P115w / M115w / P225d / ApeosPort", "Laser & Photo Xerox", "Trang tải chính hãng Fujifilm / Fuji Xerox VN", "https://support-fb.fujifilm.com/setupSupport.do"),
        ("Konica Minolta", "Universal PCL / bizhub 227 / 287 / C258", "Photocopy Konica", "Trang tải driver chính hãng Konica Minolta", "https://www.konicaminolta.eu/eu-en/support/download-centre"),
        ("Kyocera", "KX Universal Driver (ECOSYS / TASKalfa)", "Laser & Photo Kyocera", "Driver KX Universal cho hầu hết máy Kyocera", "https://www.kyoceradocumentsolutions.com/vn/en/support/downloads.html"),
        ("Sharp", "Universal Driver (AR-6020 / MX-M356 / BP)", "Photocopy Sharp", "Trang tải driver chính hãng Sharp", "https://global.sharp/products/copier/downloads/"),
        ("Samsung", "Universal Print Driver (ML-1640 / SL-M2020)", "Laser Samsung (HP)", "Driver máy in Samsung chính hãng trên cổng HP Support", "https://support.hp.com/vn-en/drivers/samsung-xpress-sl-m2020-laser-printer-series/16462592"),
        ("Pantum", "P2500 / P2500W / P2505W / M6500 / M6550NW", "Laser Văn Phòng", "Trang tải driver chính hãng Pantum", "https://global.pantum.com/support/download/driver/"),
    ];

    entries
        .iter()
        .map(|&(brand, model, tag, notes, url)| PrinterDriverEntry {
            brand: brand.to_string(),
            model: model.to_string(),
            type_tag: tag.to_string(),
            notes: notes.to_string(),
            download_url: String::new(),
            official_page_url: url.to_string(),
        })
        .collect()
}
