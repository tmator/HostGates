#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    hostgates::initialize_tls();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        hostgates::branding::APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(hostgates::ui::HostGates::new(cc)))),
    )
}
