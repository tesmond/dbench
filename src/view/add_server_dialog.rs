use eframe::egui;
use keyring::Entry;
use crate::controller::app_controller::DbenchApp;
use crate::model::server::Server;

pub fn show(app: &mut DbenchApp, ctx: &egui::Context) {
    if app.show_add_server {
        egui::Window::new("Add Server")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("Server Name:");
                ui.text_edit_singleline(&mut app.new_server.name);
                ui.label("Host:");
                ui.text_edit_singleline(&mut app.new_server.host);
                ui.label("Port:");
                ui.add(egui::DragValue::new(&mut app.new_server.port));
                ui.label("Username:");
                ui.text_edit_singleline(&mut app.new_server.user);
                ui.label("Password:");
                ui.add(egui::TextEdit::singleline(&mut app.new_password).password(true));

                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        // Validate input
                        if app.new_server.name.trim().is_empty() {
                            let _ = app.result_tx.send(Err("Server name cannot be empty".to_string()));
                            return;
                        }
                        if app.new_server.host.trim().is_empty() {
                            let _ = app.result_tx.send(Err("Host cannot be empty".to_string()));
                            return;
                        }
                        if app.new_server.user.trim().is_empty() {
                            let _ = app.result_tx.send(Err("Username cannot be empty".to_string()));
                            return;
                        }
                        if app.new_password.trim().is_empty() {
                            let _ = app.result_tx.send(Err("Password cannot be empty".to_string()));
                            return;
                        }

                        // Save password to keyring
                        if let Ok(entry) = Entry::new("dbench", &app.new_server.user) {
                            if let Err(e) = entry.set_password(&app.new_password) {
                                let _ = app.result_tx.send(Err(format!("Failed to save password: {}", e)));
                            } else {
                                app.servers.push(app.new_server.clone());
                                Server::save_servers(&app.servers);
                                app.new_server = Default::default();
                                app.new_password.clear();
                                app.show_add_server = false;
                            }
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        app.show_add_server = false;
                    }
                });
            });
    }
}