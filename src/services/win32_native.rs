//! Gọi trực tiếp Windows Win32 API (Zero-overhead, không cần .NET Runtime hay PowerShell phụ).

use crate::models::RamSnapshot;

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Security::{
        AdjustTokenPrivileges, GetTokenInformation, LookupPrivilegeValueW, TokenElevation,
        LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_ELEVATION,
        TOKEN_PRIVILEGES, TOKEN_QUERY,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
        FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::ProcessStatus::{EmptyWorkingSet, EnumProcesses};
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER,
        HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, REG_DWORD, REG_EXPAND_SZ, REG_SZ,
    };
    use windows_sys::Win32::System::SystemInformation::{
        GetFirmwareType, GlobalMemoryStatusEx, MEMORYSTATUSEX,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_SET_QUOTA,
    };
    use windows_sys::Win32::UI::Shell::{
        SHEmptyRecycleBinW, ShellExecuteW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    const IOCTL_STORAGE_GET_DEVICE_NUMBER: u32 = 0x002D_1080;
    const DRIVE_FIXED: u32 = 3;

    #[repr(C)]
    struct StorageDeviceNumber {
        device_type: u32,
        device_number: u32,
        partition_number: u32,
    }

    #[link(name = "ntdll")]
    extern "system" {
        fn NtSetSystemInformation(
            system_information_class: i32,
            system_information: *mut std::ffi::c_void,
            system_information_length: u32,
        ) -> i32;
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn is_current_process_admin() -> bool {
        unsafe {
            let mut token: HANDLE = null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut ret_len: u32 = 0;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                (&mut elevation as *mut TOKEN_ELEVATION).cast(),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            );
            CloseHandle(token);
            ok != 0 && elevation.TokenIsElevated != 0
        }
    }

    pub fn relaunch_as_administrator() -> bool {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let verb = to_wide("runas");
        let file = to_wide(&exe.to_string_lossy());
        unsafe {
            let res = ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            );
            (res as isize) > 32
        }
    }

    pub fn open_shell_target(target: &str) -> bool {
        let verb = to_wide("open");
        let file = to_wide(target);
        unsafe {
            let res = ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            );
            (res as isize) > 32
        }
    }

    pub fn get_ram_snapshot() -> RamSnapshot {
        unsafe {
            let mut st: MEMORYSTATUSEX = std::mem::zeroed();
            st.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            if GlobalMemoryStatusEx(&mut st) == 0 {
                return RamSnapshot::default();
            }
            let total_gb = st.ullTotalPhys as f64 / 1_073_741_824.0;
            let avail_gb = st.ullAvailPhys as f64 / 1_073_741_824.0;
            let used_gb = (total_gb - avail_gb).max(0.0);
            RamSnapshot {
                total_gb,
                used_gb,
                available_gb: avail_gb,
                used_percent: st.dwMemoryLoad,
            }
        }
    }

    pub fn enable_process_privilege(name: &str) -> bool {
        unsafe {
            let mut token: HANDLE = null_mut();
            if OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
                &mut token,
            ) == 0
            {
                return false;
            }
            let mut luid = std::mem::zeroed();
            let wide = to_wide(name);
            let ok = LookupPrivilegeValueW(null(), wide.as_ptr(), &mut luid) != 0;
            if ok {
                let tp = TOKEN_PRIVILEGES {
                    PrivilegeCount: 1,
                    Privileges: [LUID_AND_ATTRIBUTES {
                        Luid: luid,
                        Attributes: SE_PRIVILEGE_ENABLED,
                    }],
                };
                AdjustTokenPrivileges(token, 0, &tp, 0, null_mut(), null_mut());
            }
            CloseHandle(token);
            ok
        }
    }

    /// Dọn Working Set của toàn bộ tiến trình đang chạy + xóa Standby RAM List qua `NtSetSystemInformation`.
    pub fn optimize_ram_native() -> (f64, usize, RamSnapshot) {
        let before = get_ram_snapshot();
        let mut trimmed: usize = 0;

        unsafe {
            let mut pids = vec![0u32; 2048];
            let mut bytes_returned: u32 = 0;
            if EnumProcesses(
                pids.as_mut_ptr(),
                (pids.len() * std::mem::size_of::<u32>()) as u32,
                &mut bytes_returned,
            ) != 0
            {
                let count = (bytes_returned as usize) / std::mem::size_of::<u32>();
                for &pid in &pids[..count] {
                    if pid <= 4 {
                        continue;
                    }
                    let h = OpenProcess(
                        PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                        0,
                        pid,
                    );
                    if !h.is_null() {
                        if EmptyWorkingSet(h) != 0 {
                            trimmed += 1;
                        }
                        CloseHandle(h);
                    }
                }
            }

            // Purge Standby List (SystemMemoryListInformation = 80, MemoryPurgeStandbyList = 4)
            enable_process_privilege("SeProfileSingleProcessPrivilege");
            let mut cmd: i32 = 4;
            let _ = NtSetSystemInformation(80, (&mut cmd as *mut i32).cast(), 4);
        }

        std::thread::sleep(std::time::Duration::from_millis(250));
        let after = get_ram_snapshot();
        let freed_mb = ((after.available_gb - before.available_gb) * 1024.0).max(0.0);
        (freed_mb, trimmed, after)
    }

    pub fn empty_recycle_bin_silent() -> bool {
        unsafe {
            let hr = SHEmptyRecycleBinW(
                null_mut(),
                null(),
                SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
            );
            hr >= 0
        }
    }

    pub fn detect_firmware_type() -> String {
        unsafe {
            let mut fw: i32 = 0;
            if GetFirmwareType(&mut fw) != 0 {
                if fw == 2 {
                    return "UEFI".to_string();
                } else if fw == 1 {
                    return "Legacy".to_string();
                }
            }
        }
        if let Some(pe_fw) = read_hklm_dword(r"SYSTEM\CurrentControlSet\Control", "PEFirmwareType")
        {
            if pe_fw == 2 {
                return "UEFI".to_string();
            } else if pe_fw == 1 {
                return "Legacy".to_string();
            }
        }
        "Legacy".to_string()
    }

    pub fn try_get_disk_and_partition_number(drive_letter: &str) -> Option<(i32, i32)> {
        let ch = drive_letter.trim().chars().next()?.to_ascii_uppercase();
        if !ch.is_ascii_alphabetic() {
            return None;
        }
        let path = to_wide(&format!(r"\\.\{}:", ch));
        unsafe {
            let h = CreateFileW(
                path.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                0,
                null_mut(),
            );
            if h == INVALID_HANDLE_VALUE || h.is_null() {
                let _ = GetLastError();
                return None;
            }
            let mut out = StorageDeviceNumber {
                device_type: 0,
                device_number: 0,
                partition_number: 0,
            };
            let mut returned: u32 = 0;
            let ok = DeviceIoControl(
                h,
                IOCTL_STORAGE_GET_DEVICE_NUMBER,
                null(),
                0,
                (&mut out as *mut StorageDeviceNumber).cast(),
                std::mem::size_of::<StorageDeviceNumber>() as u32,
                &mut returned,
                null_mut(),
            );
            CloseHandle(h);
            if ok != 0 {
                Some((out.device_number as i32, out.partition_number as i32))
            } else {
                None
            }
        }
    }

    pub fn list_fixed_drives() -> Vec<(String, String, String, f64, f64)> {
        let mut results = Vec::new();
        unsafe {
            let mask = GetLogicalDrives();
            for i in 0..26u32 {
                if (mask & (1 << i)) == 0 {
                    continue;
                }
                let letter = (b'A' + i as u8) as char;
                let root = format!("{}:\\", letter);
                let wide_root = to_wide(&root);
                if GetDriveTypeW(wide_root.as_ptr()) != DRIVE_FIXED {
                    continue;
                }

                let mut free_avail: u64 = 0;
                let mut total_bytes: u64 = 0;
                let mut total_free: u64 = 0;
                if GetDiskFreeSpaceExW(
                    wide_root.as_ptr(),
                    &mut free_avail,
                    &mut total_bytes,
                    &mut total_free,
                ) == 0
                {
                    continue;
                }

                let mut vol_name = [0u16; 256];
                let mut fs_name = [0u16; 64];
                let mut serial: u32 = 0;
                let mut max_comp: u32 = 0;
                let mut flags: u32 = 0;
                let _ = GetVolumeInformationW(
                    wide_root.as_ptr(),
                    vol_name.as_mut_ptr(),
                    vol_name.len() as u32,
                    &mut serial,
                    &mut max_comp,
                    &mut flags,
                    fs_name.as_mut_ptr(),
                    fs_name.len() as u32,
                );

                let label = wide_buf_to_string(&vol_name);
                let fs = {
                    let s = wide_buf_to_string(&fs_name);
                    if s.is_empty() { "NTFS".to_string() } else { s }
                };
                results.push((
                    format!("{}:", letter),
                    label,
                    fs,
                    total_bytes as f64 / 1_073_741_824.0,
                    total_free as f64 / 1_073_741_824.0,
                ));
            }
        }
        results
    }

    fn wide_buf_to_string(buf: &[u16]) -> String {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    }

    fn read_reg_string(root: HKEY, subkey: &str, value_name: &str) -> Option<String> {
        unsafe {
            let mut hkey: HKEY = null_mut();
            let sub = to_wide(subkey);
            if RegOpenKeyExW(root, sub.as_ptr(), 0, KEY_READ | KEY_WOW64_64KEY, &mut hkey) != 0 {
                return None;
            }
            let val = to_wide(value_name);
            let mut reg_type: u32 = 0;
            let mut size: u32 = 0;
            let st = RegQueryValueExW(hkey, val.as_ptr(), null(), &mut reg_type, null_mut(), &mut size);
            if st != 0 || size == 0 || (reg_type != REG_SZ && reg_type != REG_EXPAND_SZ) {
                RegCloseKey(hkey);
                return None;
            }
            let mut buf = vec![0u16; (size as usize / 2) + 1];
            let st2 = RegQueryValueExW(
                hkey,
                val.as_ptr(),
                null(),
                &mut reg_type,
                buf.as_mut_ptr().cast(),
                &mut size,
            );
            RegCloseKey(hkey);
            if st2 != 0 {
                return None;
            }
            Some(wide_buf_to_string(&buf).trim().to_string())
        }
    }

    pub fn read_hklm_string(subkey: &str, value_name: &str) -> Option<String> {
        read_reg_string(HKEY_LOCAL_MACHINE, subkey, value_name)
    }

    pub fn read_hklm_dword(subkey: &str, value_name: &str) -> Option<u32> {
        unsafe {
            let mut hkey: HKEY = null_mut();
            let sub = to_wide(subkey);
            if RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                sub.as_ptr(),
                0,
                KEY_READ | KEY_WOW64_64KEY,
                &mut hkey,
            ) != 0
            {
                return None;
            }
            let val = to_wide(value_name);
            let mut reg_type: u32 = 0;
            let mut data: u32 = 0;
            let mut size: u32 = 4;
            let st = RegQueryValueExW(
                hkey,
                val.as_ptr(),
                null(),
                &mut reg_type,
                (&mut data as *mut u32).cast(),
                &mut size,
            );
            RegCloseKey(hkey);
            if st == 0 && reg_type == REG_DWORD {
                Some(data)
            } else {
                None
            }
        }
    }

    /// Đọc toàn bộ `DisplayName` trong Uninstall Registry (HKLM 64-bit, WOW6432Node, HKCU) cực nhanh.
    pub fn collect_installed_display_names() -> Vec<String> {
        let mut names = Vec::with_capacity(256);
        let paths: &[(HKEY, &str)] = &[
            (
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                HKEY_CURRENT_USER,
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
        ];

        for &(root, base_path) in paths {
            unsafe {
                let mut hkey: HKEY = null_mut();
                let sub = to_wide(base_path);
                if RegOpenKeyExW(root, sub.as_ptr(), 0, KEY_READ | KEY_WOW64_64KEY, &mut hkey) != 0
                {
                    continue;
                }
                let mut idx: u32 = 0;
                loop {
                    let mut name_buf = [0u16; 256];
                    let mut name_len: u32 = name_buf.len() as u32;
                    let st = RegEnumKeyExW(
                        hkey,
                        idx,
                        name_buf.as_mut_ptr(),
                        &mut name_len,
                        null(),
                        null_mut(),
                        null_mut(),
                        null_mut(),
                    );
                    if st != 0 {
                        break;
                    }
                    idx += 1;
                    let child = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                    let full_child = format!("{}\\{}", base_path, child);
                    if let Some(display) = read_reg_string(root, &full_child, "DisplayName") {
                        if !display.is_empty() {
                            names.push(display);
                        }
                    }
                }
                RegCloseKey(hkey);
            }
        }
        names
    }
}

#[cfg(windows)]
pub use imp::*;
