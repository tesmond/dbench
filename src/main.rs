mod model;
mod view;
mod controller;

use tokio::sync::mpsc;
use controller::app_controller::DbenchApp;

fn main() -> eframe::Result<()> {
    let (result_tx, result_rx) = mpsc::unbounded_channel();
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "dbench",
        options,
        Box::new(|_cc| Box::new(DbenchApp::new(result_tx, result_rx))),
    )
}