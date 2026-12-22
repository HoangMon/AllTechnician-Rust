//! Đọc nhanh danh sách phiên bản Windows bên trong file `.wim`, `.esd`, `.iso`
//! bằng parser nhị phân header WIM 208-byte (MSWIM/WLPWM) không cần quyền Admin,
//! kèm fallback `DISM /English /Get-WimInfo` và kiểm tra toàn vẹn SHA-1.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;

use regex::Regex;
use sha1::{Digest, Sha1};

use crate::models::WimImageEdition;
use crate::services::process_runner;

/// Đọc thông tin phiên bản Windows trong `.iso`, `.wim`, hoặc `.esd`.
pub async fn inspect_image(image_path: &Path) -> (Vec<WimImageEdition>, String) {
    if !image_path.exists() {
        return (Vec::new(), "File bộ cài không tồn tại.".to_string());
    }
    let ext = image_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if ext == "wim" || ext == "esd" {
        if let Ok(editions) = read_wim_xml_binary(image_path) {
            if !editions.is_empty() {
                return (
                    editions,
                    "✓ Đã đọc danh sách phiên bản trực tiếp từ header WIM/ESD (siêu tốc).".to_string(),
                );
            }
        }
        let dism = inspect_wim_via_dism(image_path).await;
        if !dism.is_empty() {
            return (dism, "✓ Đã đọc danh sách phiên bản qua DISM.".to_string());
        }
    } else if ext == "iso" {
        // Mount ISO nhanh qua PowerShell, đọc header WIM/ESD trực tiếp (binary), rồi Dismount ngay
        let ps = format!(
            r#"
$iso = '{}'
$img = $null
try {{
    $img = Mount-DiskImage -ImagePath $iso -PassThru -ErrorAction Stop
    Start-Sleep -Milliseconds 350
    $vol = ($img | Get-Volume | Where-Object {{ $_.DriveLetter }} | Select-Object -First 1)
    if ($vol) {{
        $d = "$($vol.DriveLetter):"
        $wim = Join-Path $d 'sources\install.wim'
        $esd = Join-Path $d 'sources\install.esd'
        $target = if (Test-Path $wim) {{ $wim }} elseif (Test-Path $esd) {{ $esd }} else {{ '' }}
        if ($target) {{
            dism.exe /English /Get-WimInfo /WimFile:"$target"
        }}
    }}
}} finally {{
    if ($img) {{ Dismount-DiskImage -ImagePath $iso -ErrorAction SilentlyContinue | Out-Null }}
}}
"#,
            image_path.to_string_lossy().replace('\'', "''")
        );
        let res = process_runner::run_powershell(&ps, |_| {}, Duration::from_secs(25)).await;
        let parsed = parse_dism_wim_info(&res.stdout);
        if !parsed.is_empty() {
            return (
                parsed,
                "✓ Đã đọc đầy đủ phiên bản Windows bên trong file ISO.".to_string(),
            );
        }
    }

    let file_name = image_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Windows");
    (
        fallback_editions(file_name),
        "⚠ Không đọc được danh sách tự động — đang dùng danh sách Index mặc định.".to_string(),
    )
}

/// Đọc trực tiếp header 208-byte của WIM/ESD (`MSWIM` / `WLPWM`) và giải mã UTF-16LE XML.
pub fn read_wim_xml_binary(path: &Path) -> anyhow::Result<Vec<WimImageEdition>> {
    let mut f = File::open(path)?;
    let file_len = f.metadata()?.len();
    if file_len < 208 {
        anyhow::bail!("File WIM/ESD quá nhỏ.");
    }
    let mut header = [0u8; 208];
    f.read_exact(&mut header)?;

    let magic = &header[0..5];
    if magic != b"MSWIM" && magic != b"WLPWM" {
        anyhow::bail!("Không phải định dạng MSWIM/WLPWM hợp lệ.");
    }

    let xml_size = u64::from_le_bytes(header[72..80].try_into()?) & 0x00FF_FFFF_FFFF_FFFF;
    let xml_offset = u64::from_le_bytes(header[80..88].try_into()?);

    if xml_size == 0 || xml_size > 16 * 1024 * 1024 || xml_offset == 0 || xml_offset + xml_size > file_len {
        anyhow::bail!("Vị trí XML trong WIM header không hợp lệ.");
    }

    f.seek(SeekFrom::Start(xml_offset))?;
    let mut raw_xml = vec![0u8; xml_size as usize];
    f.read_exact(&mut raw_xml)?;

    let u16s: Vec<u16> = raw_xml
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let xml_str = String::from_utf16_lossy(&u16s);
    let xml_clean = xml_str
        .trim_start_matches('\u{feff}')
        .trim_end_matches(|c| matches!(c, '\0' | ' ' | '\r' | '\n'));

    Ok(parse_wim_xml(xml_clean))
}

fn parse_wim_xml(xml: &str) -> Vec<WimImageEdition> {
    let mut editions = Vec::new();
    let img_re = Regex::new(r#"(?s)<IMAGE\s+INDEX="(\d+)">(.*?)</IMAGE>"#).unwrap();
    let tag = |block: &str, name: &str| -> String {
        let pat = format!(r"(?s)<{0}>(.*?)</{0}>", name);
        Regex::new(&pat)
            .ok()
            .and_then(|re| re.captures(block))
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default()
    };

    for cap in img_re.captures_iter(xml) {
        let index: i32 = cap[1].parse().unwrap_or(1);
        let block = &cap[2];
        let mut name = tag(block, "DISPLAYNAME");
        if name.is_empty() {
            name = tag(block, "NAME");
        }
        if name.is_empty() {
            name = format!("Windows Index {}", index);
        }
        let mut desc = tag(block, "DISPLAYDESCRIPTION");
        if desc.is_empty() {
            desc = tag(block, "DESCRIPTION");
        }
        let total_bytes: u64 = tag(block, "TOTALBYTES").parse().unwrap_or(0);
        let size_display = if total_bytes > 0 {
            format!("{:.1} GB", total_bytes as f64 / 1_073_741_824.0)
        } else {
            String::new()
        };
        let arch = match tag(block, "ARCH").as_str() {
            "0" => "x86",
            "12" => "ARM64",
            _ => "x64",
        };
        editions.push(WimImageEdition {
            index,
            name,
            description: desc,
            size_display,
            architecture: arch.to_string(),
        });
    }
    editions
}

async fn inspect_wim_via_dism(path: &Path) -> Vec<WimImageEdition> {
    let arg = format!("/WimFile:{}", path.display());
    let res = process_runner::run_process(
        "dism.exe",
        &["/English", "/Get-WimInfo", &arg],
        |_| {},
        Duration::from_secs(20),
    )
    .await;
    parse_dism_wim_info(&res.stdout)
}

pub fn parse_dism_wim_info(output: &str) -> Vec<WimImageEdition> {
    let mut list = Vec::new();
    let idx_re = Regex::new(r"(?i)^\s*Index\s*:\s*(\d+)\s*$").unwrap();
    let mut current: Option<WimImageEdition> = None;

    for line in output.lines() {
        let trimmed = line.trim();
        if let Some(cap) = idx_re.captures(trimmed) {
            if let Some(ed) = current.take() {
                list.push(ed);
            }
            let idx: i32 = cap[1].parse().unwrap_or(1);
            current = Some(WimImageEdition {
                index: idx,
                name: format!("Windows Index {}", idx),
                description: String::new(),
                size_display: String::new(),
                architecture: "x64".to_string(),
            });
        } else if let Some(ed) = current.as_mut() {
            if let Some(val) = trimmed.strip_prefix("Name :") {
                ed.name = val.trim().to_string();
            } else if let Some(val) = trimmed.strip_prefix("Description :") {
                ed.description = val.trim().to_string();
            } else if let Some(val) = trimmed.strip_prefix("Size :") {
                ed.size_display = val.trim().to_string();
            }
        }
    }
    if let Some(ed) = current {
        list.push(ed);
    }
    list
}

pub fn fallback_editions(file_name: &str) -> Vec<WimImageEdition> {
    if file_name.to_ascii_lowercase().contains("ltsc") {
        vec![WimImageEdition {
            index: 1,
            name: "Windows Enterprise LTSC".to_string(),
            description: "Bản LTSC mặc định".to_string(),
            size_display: String::new(),
            architecture: "x64".to_string(),
        }]
    } else {
        vec![
            WimImageEdition {
                index: 1,
                name: "Windows Home / Standard".to_string(),
                description: "Index 1 mặc định".to_string(),
                size_display: String::new(),
                architecture: "x64".to_string(),
            },
            WimImageEdition {
                index: 6,
                name: "Windows Pro".to_string(),
                description: "Index 6 mặc định".to_string(),
                size_display: String::new(),
                architecture: "x64".to_string(),
            },
        ]
    }
}

/// Tính SHA-1 của file ISO theo từng khối 4 MiB (dùng xác thực ISO trước khi cài thật).
pub fn compute_file_sha1(path: &Path) -> anyhow::Result<String> {
    let mut f = File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{:02x}", b)).collect())
}
