#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod audio;
mod config;
#[cfg(windows)]
mod effects;
mod geometry;
#[cfg(windows)]
mod hotkeys;
#[cfg(windows)]
mod library;
#[cfg(windows)]
mod riot;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod steam;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod ui;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() -> eframe::Result<()> {
    win::enable_dpi_awareness();
    if !win::claim_single_instance() {
        std::process::exit(0);
    }
    effects::recover_stale_state();
    install_panic_hook();

    let start_minimized = std::env::args().any(|arg| arg == "--minimized" || arg == "--tray");
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 1000.0])
            .with_min_inner_size([920.0, 620.0])
            .with_title("RustBorderless")
            .with_visible(!start_minimized)
            .with_icon(app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "RustBorderless",
        options,
        Box::new(move |cc| Ok(Box::new(app::BorderlessApp::new(cc, start_minimized)))),
    )
}

#[cfg(windows)]
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        effects::restore_system();
        previous(info);
    }));
}

#[cfg(windows)]
fn app_icon() -> eframe::egui::IconData {
    const SIZE: i32 = 32;
    const RADIUS: i32 = 6;
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let nearest_x = x.clamp(RADIUS, SIZE - 1 - RADIUS);
            let nearest_y = y.clamp(RADIUS, SIZE - 1 - RADIUS);
            let dx = x - nearest_x;
            let dy = y - nearest_y;
            if dx * dx + dy * dy <= RADIUS * RADIUS {
                let index = ((y * SIZE + x) * 4) as usize;
                rgba[index] = 94;
                rgba[index + 1] = 134;
                rgba[index + 2] = 255;
                rgba[index + 3] = 255;
            }
        }
    }

    let letter = [
        0b11110u8, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
    ];
    for (row, bits) in letter.iter().enumerate() {
        for column in 0..5 {
            if bits & (1 << (4 - column)) != 0 {
                for y in 0..3 {
                    for x in 0..3 {
                        let px = 8 + column * 3 + x;
                        let py = 5 + row as i32 * 3 + y;
                        if px < SIZE && py < SIZE {
                            let index = ((py * SIZE + px) * 4) as usize;
                            rgba[index] = 255;
                            rgba[index + 1] = 255;
                            rgba[index + 2] = 255;
                            rgba[index + 3] = 255;
                        }
                    }
                }
            }
        }
    }

    eframe::egui::IconData {
        rgba,
        width: SIZE as u32,
        height: SIZE as u32,
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("RustBorderless requires Windows.");
    std::process::exit(1);
}
