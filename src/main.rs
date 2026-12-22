#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod app;
mod config;
mod models;
mod services;
mod ui;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

use crate::app::AllTechnicianApp;
use crate::services::win32_native;

fn configure_vietnamese_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // Chỉ nạp font nhẹ (Segoe UI ~900 KB + Consolas ~400 KB), bỏ seguiemj.ttf (11 MB)
    // để giảm thời gian khởi động tới ~90% trên máy ảo (VM) và máy chip ARM64.
    let primary_font_path = if std::path::Path::new(r"C:\Windows\Fonts\segoeui.ttf").exists() {
        r"C:\Windows\Fonts\segoeui.ttf"
    } else {
        r"C:\Windows\Fonts\SegUIVar.ttf"
    };

    if let Ok(bytes) = std::fs::read(primary_font_path) {
        fonts
            .font_data
            .insert("segoe_ui".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe_ui".to_owned());
    }

    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\seguisym.ttf") {
        fonts
            .font_data
            .insert("segoe_sym".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .push("segoe_sym".to_owned());
    }

    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\consola.ttf") {
        fonts
            .font_data
            .insert("consolas".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "consolas".to_owned());
    }

    ctx.set_fonts(fonts);
}

fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/app_avatar.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

/// Nhận diện môi trường Máy ảo (VMware, VirtualBox, Hyper-V, QEMU, Parallels) hoặc Windows ARM64
/// để ưu tiên cấu hình đồ họa an toàn, tránh treo khi dò Vulkan ICD hoặc DX12 ảo hóa.
fn is_vm_or_arm64() -> bool {
    let arch = std::env::var("PROCESSOR_ARCHITECTURE")
        .unwrap_or_default()
        .to_ascii_uppercase();
    let arch_w64 = std::env::var("PROCESSOR_ARCHITEW6432")
        .unwrap_or_default()
        .to_ascii_uppercase();
    if arch.contains("ARM") || arch_w64.contains("ARM") {
        return true;
    }

    let mfg = win32_native::read_hklm_string(
        r"HARDWARE\DESCRIPTION\System\BIOS",
        "SystemManufacturer",
    )
    .unwrap_or_default()
    .to_ascii_lowercase();
    let prod = win32_native::read_hklm_string(
        r"HARDWARE\DESCRIPTION\System\BIOS",
        "SystemProductName",
    )
    .unwrap_or_default()
    .to_ascii_lowercase();
    let combined = format!("{} {}", mfg, prod);
    [
        "vmware",
        "virtualbox",
        "innotek",
        "qemu",
        "parallels",
        "virtual machine",
        "kvm",
        "xen",
        "bochs",
        "hyper-v",
    ]
    .iter()
    .any(|kw| combined.contains(kw))
}

fn build_viewport() -> egui::ViewportBuilder {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("AllTechnician")
        .with_inner_size([1280.0, 780.0])
        .with_min_inner_size([1080.0, 680.0]);
    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    viewport
}

fn build_wgpu_options() -> eframe::NativeOptions {
    let mut wgpu_cfg = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(ref mut setup) = wgpu_cfg.wgpu_setup {
        // Chỉ dùng DX12 trên Windows (loại bỏ dò Vulkan ICD vốn hay treo trên VM/ARM64)
        setup.instance_descriptor.backends = eframe::wgpu::Backends::DX12;
        setup.power_preference = eframe::wgpu::PowerPreference::LowPower;
    }

    eframe::NativeOptions {
        viewport: build_viewport(),
        renderer: eframe::Renderer::Wgpu,
        hardware_acceleration: eframe::HardwareAcceleration::Preferred,
        wgpu_options: wgpu_cfg,
        ..Default::default()
    }
}

fn build_glow_options(hw_accel: eframe::HardwareAcceleration) -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: build_viewport(),
        renderer: eframe::Renderer::Glow,
        hardware_acceleration: hw_accel,
        ..Default::default()
    }
}

fn main() -> eframe::Result<()> {
    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .expect("Không thể khởi tạo Tokio Runtime"),
    );

    let vm_or_arm = is_vm_or_arm64();

    // Trên Máy ảo / ARM64: ưu tiên OpenGL (Glow) khởi động tức thì, rồi dự phòng WGPU DX12 -> Software.
    // Trên máy thật x64: ưu tiên WGPU DX12, rồi dự phòng OpenGL (Glow) -> Software.
    let attempts: [eframe::NativeOptions; 3] = if vm_or_arm {
        [
            build_glow_options(eframe::HardwareAcceleration::Preferred),
            build_wgpu_options(),
            build_glow_options(eframe::HardwareAcceleration::Off),
        ]
    } else {
        [
            build_wgpu_options(),
            build_glow_options(eframe::HardwareAcceleration::Preferred),
            build_glow_options(eframe::HardwareAcceleration::Off),
        ]
    };

    let mut last_err = None;
    for opts in attempts {
        let rt_c = rt.clone();
        match eframe::run_native(
            "AllTechnician",
            opts,
            Box::new(move |cc| {
                configure_vietnamese_fonts(&cc.egui_ctx);
                Ok(Box::new(AllTechnicianApp::new(rt_c, &cc.egui_ctx)))
            }),
        ) {
            Ok(()) => return Ok(()),
            Err(e) => last_err = Some(e),
        }
    }

    Err(last_err.unwrap())
}
