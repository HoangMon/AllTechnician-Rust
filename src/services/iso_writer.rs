//! Bộ đóng gói ISO 9660 (Level 3, hỗ trợ file > 4 GB) + Joliet (tên dài UTF-16BE)
//! + El Torito Dual-Boot (BIOS `etfsboot.com` + UEFI `efisys.bin`) thuần Rust 100%.
//! Loại bỏ hoàn toàn sự phụ thuộc vào `oscdimg.exe` / Windows ADK bên ngoài.

use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

const SECTOR_SIZE: usize = 2048;
/// Kích thước tối đa mỗi extent ISO 9660 Level 3 (chia hết cho 2048, < 4 GiB).
const MAX_EXTENT_BYTES: u64 = 0xFFFF_F800;

struct TreeNode {
    name: String,
    iso_name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
    children: Vec<usize>,
    parent: usize,
    // LBA & size sau khi tính layout
    data_lba: u32,
    iso_dir_lba: u32,
    iso_dir_size: u32,
    joliet_dir_lba: u32,
    joliet_dir_size: u32,
}

fn write_both_u16(buf: &mut [u8], val: u16) {
    buf[0..2].copy_from_slice(&val.to_le_bytes());
    buf[2..4].copy_from_slice(&val.to_be_bytes());
}

fn write_both_u32(buf: &mut [u8], val: u32) {
    buf[0..4].copy_from_slice(&val.to_le_bytes());
    buf[4..8].copy_from_slice(&val.to_be_bytes());
}

fn sectors_for(bytes: u64) -> u32 {
    if bytes == 0 {
        0
    } else {
        bytes.div_ceil(SECTOR_SIZE as u64) as u32
    }
}

fn sanitize_iso_name(name: &str, is_dir: bool, disambig: usize) -> String {
    let clean: String = name
        .to_ascii_uppercase()
        .chars()
        .map(|c| {
            if c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if is_dir {
        let mut s: String = clean.chars().filter(|&c| c != '.').take(30).collect();
        if s.is_empty() {
            s = format!("DIR_{}", disambig);
        }
        if disambig > 0 {
            let suffix = format!("_{}", disambig);
            s.truncate(30usize.saturating_sub(suffix.len()));
            s.push_str(&suffix);
        }
        s
    } else {
        let (stem, ext) = match clean.rfind('.') {
            Some(pos) if pos > 0 => (&clean[..pos], &clean[pos + 1..]),
            _ => (clean.as_str(), ""),
        };
        let mut s_stem: String = stem.chars().filter(|&c| c != '.').take(24).collect();
        let s_ext: String = ext.chars().filter(|&c| c != '.').take(6).collect();
        if s_stem.is_empty() {
            s_stem = format!("FILE_{}", disambig);
        }
        if disambig > 0 {
            let suffix = format!("_{}", disambig);
            s_stem.truncate(24usize.saturating_sub(suffix.len()));
            s_stem.push_str(&suffix);
        }
        if s_ext.is_empty() {
            format!("{};1", s_stem)
        } else {
            format!("{}.{};1", s_stem, s_ext)
        }
    }
}

fn encode_joliet_name(name: &str, is_dir: bool) -> Vec<u8> {
    let full = if is_dir {
        name.to_string()
    } else {
        format!("{};1", name)
    };
    let mut units: Vec<u16> = full.encode_utf16().collect();
    if units.len() > 64 {
        units.truncate(64);
    }
    let mut out = Vec::with_capacity(units.len() * 2);
    for u in units {
        out.extend_from_slice(&u.to_be_bytes());
    }
    out
}

fn build_tree(root: &Path) -> io::Result<Vec<TreeNode>> {
    let mut nodes = vec![TreeNode {
        name: String::new(),
        iso_name: String::new(),
        path: root.to_path_buf(),
        is_dir: true,
        size: 0,
        children: Vec::new(),
        parent: 0,
        data_lba: 0,
        iso_dir_lba: 0,
        iso_dir_size: 0,
        joliet_dir_lba: 0,
        joliet_dir_size: 0,
    }];

    let mut queue = std::collections::VecDeque::new();
    queue.push_back(0usize);

    while let Some(dir_idx) = queue.pop_front() {
        let dir_path = nodes[dir_idx].path.clone();
        let mut entries: Vec<(String, PathBuf, bool, u64)> = Vec::new();
        for entry in fs::read_dir(&dir_path)? {
            let entry = entry?;
            let meta = entry.metadata()?;
            let name = entry.file_name().to_string_lossy().to_string();
            let is_dir = meta.is_dir();
            let size = if is_dir { 0 } else { meta.len() };
            entries.push((name, entry.path(), is_dir, size));
        }
        entries.sort_by(|a, b| a.0.to_ascii_uppercase().cmp(&b.0.to_ascii_uppercase()));

        let mut used_iso = std::collections::HashSet::new();
        let mut child_indices = Vec::new();
        for (name, path, is_dir, size) in entries {
            let mut disambig = 0usize;
            let iso_name = loop {
                let cand = sanitize_iso_name(&name, is_dir, disambig);
                if used_iso.insert(cand.clone()) {
                    break cand;
                }
                disambig += 1;
            };
            let idx = nodes.len();
            nodes.push(TreeNode {
                name,
                iso_name,
                path,
                is_dir,
                size,
                children: Vec::new(),
                parent: dir_idx,
                data_lba: 0,
                iso_dir_lba: 0,
                iso_dir_size: 0,
                joliet_dir_lba: 0,
                joliet_dir_size: 0,
            });
            child_indices.push(idx);
            if is_dir {
                queue.push_back(idx);
            }
        }
        nodes[dir_idx].children = child_indices;
    }

    Ok(nodes)
}

fn make_dir_record(lba: u32, size: u32, flags: u8, id_bytes: &[u8]) -> Vec<u8> {
    let mut len = 33 + id_bytes.len();
    if len % 2 != 0 {
        len += 1;
    }
    let mut rec = vec![0u8; len];
    rec[0] = len as u8;
    rec[1] = 0; // extended attribute length
    write_both_u32(&mut rec[2..10], lba);
    write_both_u32(&mut rec[10..18], size);
    // Recording date/time (2026-01-01 00:00:00 UTC)
    rec[18] = 126; // years since 1900
    rec[19] = 1;
    rec[20] = 1;
    rec[21] = 0;
    rec[22] = 0;
    rec[23] = 0;
    rec[24] = 0;
    rec[25] = flags;
    rec[26] = 0;
    rec[27] = 0;
    write_both_u16(&mut rec[28..32], 1); // volume sequence number
    rec[32] = id_bytes.len() as u8;
    rec[33..33 + id_bytes.len()].copy_from_slice(id_bytes);
    rec
}

fn serialize_directory(nodes: &[TreeNode], dir_idx: usize, joliet: bool) -> Vec<u8> {
    let mut buf = Vec::new();
    let mut append_rec = |rec: Vec<u8>| {
        let pos_in_sector = buf.len() % SECTOR_SIZE;
        if pos_in_sector + rec.len() > SECTOR_SIZE {
            buf.resize(buf.len() + (SECTOR_SIZE - pos_in_sector), 0);
        }
        buf.extend_from_slice(&rec);
    };

    let self_node = &nodes[dir_idx];
    let parent_node = &nodes[self_node.parent];
    let (self_lba, self_sz) = if joliet {
        (self_node.joliet_dir_lba, self_node.joliet_dir_size)
    } else {
        (self_node.iso_dir_lba, self_node.iso_dir_size)
    };
    let (par_lba, par_sz) = if joliet {
        (parent_node.joliet_dir_lba, parent_node.joliet_dir_size)
    } else {
        (parent_node.iso_dir_lba, parent_node.iso_dir_size)
    };

    // "." and ".."
    append_rec(make_dir_record(self_lba, self_sz, 0x02, &[0x00]));
    append_rec(make_dir_record(par_lba, par_sz, 0x02, &[0x01]));

    for &child_idx in &self_node.children {
        let child = &nodes[child_idx];
        let id_bytes = if joliet {
            encode_joliet_name(&child.name, child.is_dir)
        } else {
            child.iso_name.as_bytes().to_vec()
        };
        if child.is_dir {
            let (clba, csz) = if joliet {
                (child.joliet_dir_lba, child.joliet_dir_size)
            } else {
                (child.iso_dir_lba, child.iso_dir_size)
            };
            append_rec(make_dir_record(clba, csz, 0x02, &id_bytes));
        } else if child.size <= MAX_EXTENT_BYTES {
            append_rec(make_dir_record(child.data_lba, child.size as u32, 0x00, &id_bytes));
        } else {
            // ISO 9660 Level 3 multi-extent cho file > 4 GB (như install.wim lớn)
            let mut rem = child.size;
            let mut cur_lba = child.data_lba;
            while rem > 0 {
                let chunk = rem.min(MAX_EXTENT_BYTES);
                let is_more = rem > chunk;
                let flags = if is_more { 0x80 } else { 0x00 };
                append_rec(make_dir_record(cur_lba, chunk as u32, flags, &id_bytes));
                cur_lba += sectors_for(chunk);
                rem -= chunk;
            }
        }
    }

    if buf.is_empty() {
        buf.resize(SECTOR_SIZE, 0);
    } else if buf.len() % SECTOR_SIZE != 0 {
        buf.resize(buf.len() + (SECTOR_SIZE - (buf.len() % SECTOR_SIZE)), 0);
    }
    buf
}

fn build_path_table(nodes: &[TreeNode], dir_indices: &[usize], joliet: bool, big_endian: bool) -> Vec<u8> {
    let mut idx_to_pt: std::collections::HashMap<usize, u16> = std::collections::HashMap::new();
    for (pos, &node_idx) in dir_indices.iter().enumerate() {
        idx_to_pt.insert(node_idx, (pos + 1) as u16);
    }
    let mut out = Vec::new();
    for &node_idx in dir_indices {
        let node = &nodes[node_idx];
        let id = if node_idx == 0 {
            vec![0x00]
        } else if joliet {
            encode_joliet_name(&node.name, true)
        } else {
            node.iso_name.as_bytes().to_vec()
        };
        let lba = if joliet {
            node.joliet_dir_lba
        } else {
            node.iso_dir_lba
        };
        let parent_pt = *idx_to_pt.get(&node.parent).unwrap_or(&1);

        out.push(id.len() as u8);
        out.push(0); // ext attr len
        if big_endian {
            out.extend_from_slice(&lba.to_be_bytes());
            out.extend_from_slice(&parent_pt.to_be_bytes());
        } else {
            out.extend_from_slice(&lba.to_le_bytes());
            out.extend_from_slice(&parent_pt.to_le_bytes());
        }
        out.extend_from_slice(&id);
        if id.len() % 2 != 0 {
            out.push(0);
        }
    }
    out
}

fn find_relative_file(nodes: &[TreeNode], rel_lower: &str) -> Option<usize> {
    let target = rel_lower.replace('\\', "/").to_ascii_lowercase();
    for (idx, n) in nodes.iter().enumerate() {
        if n.is_dir {
            continue;
        }
        // Reconstruct relative path
        let mut parts = vec![n.name.as_str()];
        let mut cur = n.parent;
        while cur != 0 {
            parts.push(nodes[cur].name.as_str());
            cur = nodes[cur].parent;
        }
        parts.reverse();
        if parts.join("/").to_ascii_lowercase() == target {
            return Some(idx);
        }
    }
    None
}

fn build_el_torito_catalog(
    bios_boot: Option<(u32, u64)>,
    uefi_boot: Option<(u32, u64)>,
) -> [u8; SECTOR_SIZE] {
    let mut cat = [0u8; SECTOR_SIZE];

    let primary_is_bios = bios_boot.is_some();
    let (init_lba, init_size, init_platform) = if let Some((lba, sz)) = bios_boot {
        (lba, sz, 0x00u8)
    } else if let Some((lba, sz)) = uefi_boot {
        (lba, sz, 0xEFu8)
    } else {
        return cat;
    };

    // Validation Entry (bytes 0..32)
    cat[0] = 0x01; // Header ID
    cat[1] = init_platform; // Platform ID (0x00 = 80x86 BIOS, 0xEF = UEFI)
    let id_str = b"AllTechnician";
    cat[4..4 + id_str.len()].copy_from_slice(id_str);
    cat[30] = 0x55;
    cat[31] = 0xAA;

    // Checksum so sum of all 16 u16 LE words == 0
    let mut sum: u16 = 0;
    for i in (0..32).step_by(2) {
        if i == 28 {
            continue;
        }
        let w = u16::from_le_bytes([cat[i], cat[i + 1]]);
        sum = sum.wrapping_add(w);
    }
    let checksum = (0u16).wrapping_sub(sum);
    cat[28..30].copy_from_slice(&checksum.to_le_bytes());

    // Initial / Default Entry (bytes 32..64)
    let init_sectors_512 = init_size.div_ceil(512).min(0xFFFF) as u16;
    cat[32] = 0x88; // Bootable
    cat[33] = 0x00; // No emulation
    cat[38..40].copy_from_slice(&init_sectors_512.to_le_bytes());
    cat[40..44].copy_from_slice(&init_lba.to_le_bytes());

    // Nếu có cả BIOS + UEFI -> thêm Section Header + Section Entry cho UEFI (Platform 0xEF)
    if primary_is_bios {
        if let Some((uefi_lba, uefi_sz)) = uefi_boot {
            // Section Header Entry (bytes 64..96)
            cat[64] = 0x91; // Final section header
            cat[65] = 0xEF; // UEFI Platform
            cat[66..68].copy_from_slice(&1u16.to_le_bytes()); // 1 section entry follows
            let sec_id = b"UEFI";
            cat[68..68 + sec_id.len()].copy_from_slice(sec_id);

            // Section Entry (bytes 96..128)
            let uefi_sectors_512 = uefi_sz.div_ceil(512).min(0xFFFF) as u16;
            cat[96] = 0x88; // Bootable
            cat[97] = 0x00; // No emulation
            cat[102..104].copy_from_slice(&uefi_sectors_512.to_le_bytes());
            cat[104..108].copy_from_slice(&uefi_lba.to_le_bytes());
        }
    }

    cat
}

fn build_pvd_or_svd(
    is_joliet: bool,
    volume_label: &str,
    total_sectors: u32,
    pt_size: u32,
    pt_l_lba: u32,
    pt_m_lba: u32,
    root_lba: u32,
    root_size: u32,
) -> [u8; SECTOR_SIZE] {
    let mut s = [0u8; SECTOR_SIZE];
    s[0] = if is_joliet { 2 } else { 1 };
    s[1..6].copy_from_slice(b"CD001");
    s[6] = 1;

    if is_joliet {
        // System ID & Volume ID in UCS-2BE
        let label_u16: Vec<u16> = volume_label.encode_utf16().take(16).collect();
        for (i, u) in label_u16.iter().enumerate() {
            s[40 + i * 2..40 + i * 2 + 2].copy_from_slice(&u.to_be_bytes());
        }
        // Joliet Level 3 Escape Sequence: %/E (0x25 0x2F 0x45)
        s[88] = 0x25;
        s[89] = 0x2F;
        s[90] = 0x45;
    } else {
        s[8..40].fill(b' ');
        let sys = b"WINDOWS";
        s[8..8 + sys.len()].copy_from_slice(sys);
        s[40..72].fill(b' ');
        let vol: String = volume_label
            .to_ascii_uppercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
            .take(32)
            .collect();
        s[40..40 + vol.len()].copy_from_slice(vol.as_bytes());
    }

    write_both_u32(&mut s[80..88], total_sectors);
    write_both_u16(&mut s[120..124], 1); // Volume set size
    write_both_u16(&mut s[124..128], 1); // Volume sequence number
    write_both_u16(&mut s[128..132], SECTOR_SIZE as u16); // Logical block size
    write_both_u32(&mut s[132..140], pt_size);
    s[140..144].copy_from_slice(&pt_l_lba.to_le_bytes());
    s[148..152].copy_from_slice(&pt_m_lba.to_be_bytes());

    // Root Directory Record (34 bytes at offset 156..190)
    let root_rec = make_dir_record(root_lba, root_size, 0x02, &[0x00]);
    s[156..156 + root_rec.len()].copy_from_slice(&root_rec);

    // Date/time fields
    let ts = b"2026010100000000";
    s[813..829].copy_from_slice(ts);
    s[830..846].copy_from_slice(ts);
    s[881] = 1; // File structure version
    s
}

/// Đóng gói thư mục `source_dir` thành tệp `.iso` chuẩn ISO 9660 Level 3 + Joliet + El Torito Dual-Boot (BIOS + UEFI)
/// hoàn toàn bằng Rust thuần, không phụ thuộc `oscdimg.exe`.
pub fn build_bootable_iso<F>(
    source_dir: &Path,
    output_iso: &Path,
    volume_label: &str,
    mut on_log: F,
) -> io::Result<u64>
where
    F: FnMut(String),
{
    let mut nodes = build_tree(source_dir)?;
    let dir_indices: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.is_dir)
        .map(|(i, _)| i)
        .collect();
    let file_indices: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| !n.is_dir)
        .map(|(i, _)| i)
        .collect();

    let bios_idx = find_relative_file(&nodes, "boot/etfsboot.com");
    let uefi_idx = find_relative_file(&nodes, "efi/microsoft/boot/efisys.bin")
        .or_else(|| find_relative_file(&nodes, "efi/microsoft/boot/efisys_noprompt.bin"));
    let has_boot = bios_idx.is_some() || uefi_idx.is_some();

    on_log(format!(
        "  → Pure-Rust ISO Builder: {} thư mục, {} tệp | BIOS Boot: {} | UEFI Boot: {}",
        dir_indices.len(),
        file_indices.len(),
        if bios_idx.is_some() { "Có" } else { "Không" },
        if uefi_idx.is_some() { "Có" } else { "Không" },
    ));

    // Tính kích thước sơ bộ của các thư mục (2 pass vì size của chính thư mục nằm trong record)
    for &di in &dir_indices {
        let iso_sz = serialize_directory(&nodes, di, false).len() as u32;
        let jol_sz = serialize_directory(&nodes, di, true).len() as u32;
        nodes[di].iso_dir_size = iso_sz;
        nodes[di].joliet_dir_size = jol_sz;
    }

    // Phân bổ LBA:
    // 0..16: System area
    // 16: PVD
    // 17: Boot Record (nếu has_boot)
    // 17/18: Joliet SVD
    // 18/19: Terminator
    // next: Boot Catalog (1 sector nếu has_boot)
    let mut cur_lba: u32 = 16 + 1 + if has_boot { 1 } else { 0 } + 1 + 1;
    let boot_cat_lba = if has_boot {
        let l = cur_lba;
        cur_lba += 1;
        Some(l)
    } else {
        None
    };

    // Path tables (tính kích thước)
    let iso_pt_l_len = build_path_table(&nodes, &dir_indices, false, false).len() as u32;
    let jol_pt_l_len = build_path_table(&nodes, &dir_indices, true, false).len() as u32;
    let iso_pt_secs = sectors_for(iso_pt_l_len as u64).max(1);
    let jol_pt_secs = sectors_for(jol_pt_l_len as u64).max(1);

    let iso_pt_l_lba = cur_lba;
    cur_lba += iso_pt_secs;
    let iso_pt_m_lba = cur_lba;
    cur_lba += iso_pt_secs;
    let jol_pt_l_lba = cur_lba;
    cur_lba += jol_pt_secs;
    let jol_pt_m_lba = cur_lba;
    cur_lba += jol_pt_secs;

    // Gán LBA cho tất cả thư mục ISO & Joliet
    for &di in &dir_indices {
        nodes[di].iso_dir_lba = cur_lba;
        cur_lba += sectors_for(nodes[di].iso_dir_size as u64).max(1);
    }
    for &di in &dir_indices {
        nodes[di].joliet_dir_lba = cur_lba;
        cur_lba += sectors_for(nodes[di].joliet_dir_size as u64).max(1);
    }

    // Gán LBA cho tất cả file
    for &fi in &file_indices {
        nodes[fi].data_lba = cur_lba;
        cur_lba += sectors_for(nodes[fi].size);
    }
    let total_sectors = cur_lba;

    if let Some(parent) = output_iso.parent() {
        fs::create_dir_all(parent)?;
    }
    let out_file = File::create(output_iso)?;
    let mut w = BufWriter::with_capacity(1024 * 1024, out_file);

    // 1. System Area (16 sectors = 32 KB zeros)
    let zeros = [0u8; SECTOR_SIZE];
    for _ in 0..16 {
        w.write_all(&zeros)?;
    }

    // 2. Primary Volume Descriptor (sector 16)
    let pvd = build_pvd_or_svd(
        false,
        volume_label,
        total_sectors,
        iso_pt_l_len,
        iso_pt_l_lba,
        iso_pt_m_lba,
        nodes[0].iso_dir_lba,
        nodes[0].iso_dir_size,
    );
    w.write_all(&pvd)?;

    // 3. El Torito Boot Record Volume Descriptor (nếu có file boot)
    if let Some(cat_lba) = boot_cat_lba {
        let mut br = [0u8; SECTOR_SIZE];
        br[0] = 0; // Boot Record type
        br[1..6].copy_from_slice(b"CD001");
        br[6] = 1;
        let spec = b"EL TORITO SPECIFICATION";
        br[7..7 + spec.len()].copy_from_slice(spec);
        br[71..75].copy_from_slice(&cat_lba.to_le_bytes());
        w.write_all(&br)?;
    }

    // 4. Joliet Supplementary Volume Descriptor
    let svd = build_pvd_or_svd(
        true,
        volume_label,
        total_sectors,
        jol_pt_l_len,
        jol_pt_l_lba,
        jol_pt_m_lba,
        nodes[0].joliet_dir_lba,
        nodes[0].joliet_dir_size,
    );
    w.write_all(&svd)?;

    // 5. Volume Descriptor Set Terminator
    let mut term = [0u8; SECTOR_SIZE];
    term[0] = 255;
    term[1..6].copy_from_slice(b"CD001");
    term[6] = 1;
    w.write_all(&term)?;

    // 6. El Torito Boot Catalog
    if boot_cat_lba.is_some() {
        let bios_pair = bios_idx.map(|i| (nodes[i].data_lba, nodes[i].size));
        let uefi_pair = uefi_idx.map(|i| (nodes[i].data_lba, nodes[i].size));
        let cat = build_el_torito_catalog(bios_pair, uefi_pair);
        w.write_all(&cat)?;
    }

    // 7. Path Tables (padded to sector boundaries)
    let write_padded = |w: &mut BufWriter<File>, data: &[u8]| -> io::Result<()> {
        w.write_all(data)?;
        let rem = data.len() % SECTOR_SIZE;
        if rem != 0 {
            w.write_all(&zeros[..SECTOR_SIZE - rem])?;
        } else if data.is_empty() {
            w.write_all(&zeros)?;
        }
        Ok(())
    };
    write_padded(&mut w, &build_path_table(&nodes, &dir_indices, false, false))?;
    write_padded(&mut w, &build_path_table(&nodes, &dir_indices, false, true))?;
    write_padded(&mut w, &build_path_table(&nodes, &dir_indices, true, false))?;
    write_padded(&mut w, &build_path_table(&nodes, &dir_indices, true, true))?;

    // 8. Directory Extents (ISO & Joliet)
    for &di in &dir_indices {
        let data = serialize_directory(&nodes, di, false);
        w.write_all(&data)?;
    }
    for &di in &dir_indices {
        let data = serialize_directory(&nodes, di, true);
        w.write_all(&data)?;
    }

    // 9. Stream File Data Extents (1 MB buffer, không ngốn RAM với file lớn)
    let mut copy_buf = vec![0u8; 1024 * 1024];
    for &fi in &file_indices {
        let node = &nodes[fi];
        if node.size == 0 {
            continue;
        }
        let mut f = File::open(&node.path)?;
        let mut written: u64 = 0;
        loop {
            let n = f.read(&mut copy_buf)?;
            if n == 0 {
                break;
            }
            w.write_all(&copy_buf[..n])?;
            written += n as u64;
        }
        let rem = (written % SECTOR_SIZE as u64) as usize;
        if rem != 0 {
            w.write_all(&zeros[..SECTOR_SIZE - rem])?;
        }
    }

    w.flush()?;
    Ok(total_sectors as u64 * SECTOR_SIZE as u64)
}
