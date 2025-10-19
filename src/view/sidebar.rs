use eframe::egui;
use std::sync::{Arc, Mutex};
use tokio_postgres::NoTls;
use keyring::Entry;
use crate::controller::app_controller::DbenchApp;

pub fn show(app: &mut DbenchApp, ctx: &egui::Context) {
    egui::SidePanel::left("sidebar")
        .resizable(true)
        .default_width(200.0)
        .show(ctx, |ui| {
            ui.heading("Object Explorer");

            if ui.button("Add Server").clicked() {
                app.show_add_server = true;
            }

            egui::CollapsingHeader::new("Servers")
                .default_open(true)
                .show(ui, |ui| {
                    for (i, server) in app.servers.iter().enumerate() {
                        let selected = app.selected_server == Some(i);
                        if ui.selectable_label(selected, &server.name).clicked() {
                            app.selected_server = Some(i);
                        }
                    }
                });

            // Connection section
            ui.separator();
            ui.heading("Connection");
            if let Some(idx) = app.selected_server {
                let server = &app.servers[idx];
                ui.label(format!("Selected: {}", server.name));
                if ui.button("Connect").clicked() {
                    // Try to get password from keyring
                    if let Ok(entry) = Entry::new("dbench", &server.user) {
                        if let Ok(password) = entry.get_password() {
                            let conn_str = format!("host={} port={} user={} password={}", server.host, server.port, server.user, password);
                            let client_arc = Arc::new(Mutex::new(None));
                            let client_clone = Arc::clone(&client_arc);
                            let tx_clone = app.result_tx.clone();
                            let tx = app.result_tx.clone();
                            tokio::spawn(async move {
                                match tokio_postgres::connect(&conn_str, NoTls).await {
                                    Ok((client, connection)) => {
                                        tokio::spawn(async move {
                                            if let Err(e) = connection.await {
                                                let _ = tx_clone.send(Err(format!("connection error: {}", e)));
                                            }
                                        });
                                        *client_clone.lock().unwrap() = Some(client);
                                        let _ = tx.send(Ok((vec![], vec![])));
                                    }
                                    Err(e) => {
                                        let _ = tx.send(Err(format!("connect error: {}", e)));
                                    }
                                }
                            });
                            app.client = Some(client_arc);
                        } else {
                            let _ = app.result_tx.send(Err("Password not found in credential store".to_string()));
                        }
                    }
                }
            }
            if let Some(client_arc) = &app.client {
                if let Ok(guard) = client_arc.lock() {
                    if guard.as_ref().is_some() {
                        ui.label("Connected");
                    }
                }
            }

            ui.separator();
            ui.heading("Databases");

            egui::CollapsingHeader::new("Databases")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label("postgres");
                    ui.label("myapp");
                });

            egui::CollapsingHeader::new("Schemas")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label("public");
                    ui.label("private");
                });

            egui::CollapsingHeader::new("Tables")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label("users");
                    ui.label("orders");
                });
        });
}