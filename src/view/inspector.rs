use eframe::egui;
use crate::controller::app_controller::DbenchApp;

pub fn show(_app: &mut DbenchApp, ctx: &egui::Context) {
    egui::SidePanel::right("inspector")
        .resizable(true)
        .default_width(250.0)
        .show(ctx, |ui| {
            ui.heading("Inspector");
            ui.label("Properties");
            ui.label("Indexes");
            ui.label("Constraints");
            // TODO: Context-sensitive content
        });
}