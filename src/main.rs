mod model;
mod view;
mod controller;

use tokio::sync::mpsc;
use controller::app_controller::DbenchApp;
use image::GenericImageView;

#[tokio::main]
async fn main() -> eframe::Result<()> {
    let (result_tx, result_rx) = mpsc::unbounded_channel();
    
    // Load application icon
    let icon = image::open("icon.png").expect("Failed to load icon");
    let (width, height) = icon.dimensions();
    let rgba = icon.to_rgba8();
    let icon_data = egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    };
    
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon_data),
        ..Default::default()
    };
    
    eframe::run_native(
        "dbench",
        options,
        Box::new(|_cc| Box::new(DbenchApp::new(result_tx, result_rx))),
    )
}