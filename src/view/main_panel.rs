use eframe::egui;
use egui_extras::{TableBuilder, Column};
use std::sync::Arc;
use crate::controller::app_controller::{DbenchApp, Tab};

pub fn show(app: &mut DbenchApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        // Only show tabs if there are database connections
        if app.database_tabs.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.heading("Welcome to dbench");
                ui.label("Double-click or right-click on a server in the sidebar to connect.");
            });
            return;
        }

        // Tab bar
        ui.horizontal(|ui| {
            // Database tabs
            for i in 0..app.database_tabs.len() {
                let db_tab = &app.database_tabs[i];
                let tab_name = format!("{} ({})", db_tab.server_name, if db_tab.client.as_ref().and_then(|c| c.lock().ok()).map_or(false, |c| c.is_some()) { "Connected" } else { "Connecting..." });
                let selected = matches!(app.current_tab, Tab::Database(idx) if idx == i);
                
                ui.horizontal(|ui| {
                    if ui.selectable_label(selected, &tab_name).clicked() {
                        app.current_tab = Tab::Database(i);
                    }
                    // Close button
                    if ui.small_button("×").on_hover_text("Close connection").clicked() {
                        app.close_database_tab(i);
                        return; // Exit early as the tabs vector has changed
                    }
                });
            }
        });

        ui.separator();

        match app.current_tab {
            Tab::Database(tab_index) => {
                if let Some(db_tab) = app.database_tabs.get_mut(tab_index) {
                    ui.heading(&format!("Connected to: {} - {}", 
                        db_tab.server_name, 
                        db_tab.selected_database.as_deref().unwrap_or("Unknown Database")
                    ));
                    
                    ui.separator();
                    
                    // SQL Query Editor - full width
                    ui.label("SQL Query:");
                    // Use a multiline text editor (monospace is theme-dependent)
                    let response = ui.add(
                        egui::TextEdit::multiline(&mut db_tab.sql_query)
                            .desired_width(f32::INFINITY)
                            .desired_rows(8)
                    );

                    // (Completions removed)
                    
                    // Run Query button
                    ui.horizontal(|ui| {
                        if ui.button("Run Query").clicked() && !db_tab.sql_query.is_empty() && !db_tab.is_query_running {
                            if let Some(client_arc) = &db_tab.client {
                                db_tab.is_query_running = true;
                                let query = db_tab.sql_query.clone();
                                let client_arc_clone = Arc::clone(client_arc);
                                let tx = app.result_tx.clone();
                                
                                tokio::spawn(async move {
                                    let client_arc = {
                                        let guard = client_arc_clone.lock().unwrap();
                                        guard.as_ref().unwrap().clone()
                                    };
                                    
                                    match client_arc.query(&query, &[]).await {
                                        Ok(rows) => {
                                            let mut column_names = Vec::new();
                                            let mut results = Vec::new();
                                            
                                            if let Some(first_row) = rows.first() {
                                                for column in first_row.columns() {
                                                    column_names.push(column.name().to_string());
                                                }
                                            }
                                            
                                            for row in rows {
                                                let mut row_data = Vec::new();
                                                        for i in 0..row.len() {
                                                            // Try to extract as String first, otherwise fall back to debug formatting
                                                            let col_meta = row.columns().get(i);
                                                            let value = if let Ok(s) = row.try_get::<usize, String>(i) {
                                                                s
                                                            } else if let Ok(b) = row.try_get::<usize, Vec<u8>>(i) {
                                                                // Binary/blob -> show as hex-ish or placeholder
                                                                format!("<binary {} bytes>", b.len())
                                                            } else if let Ok(i64v) = row.try_get::<usize, i64>(i) {
                                                                i64v.to_string()
                                                            } else if let Ok(f64v) = row.try_get::<usize, f64>(i) {
                                                                f64v.to_string()
                                                            } else if let Ok(boolv) = row.try_get::<usize, bool>(i) {
                                                                boolv.to_string()
                                                            } else if let Some(col_meta) = col_meta {
                                                                // Last resort: try to format via debug
                                                                match row.try_get::<usize, String>(i) {
                                                                    Ok(s) => s,
                                                                    Err(_) => format!("<value:{:?}>", col_meta.type_()),
                                                                }
                                                            } else {
                                                                "<unknown>".to_string()
                                                            };
                                                            row_data.push(value);
                                                        }
                                                results.push(row_data);
                                            }
                                            
                                            let _ = tx.send(Ok((column_names, results)));
                                        }
                                        Err(e) => {
                                            let _ = tx.send(Err(format!("Query error: {}", e)));
                                        }
                                    }
                                });
                            }
                        }
                        
                        if db_tab.is_query_running {
                            ui.label("Running query...");
                        }
                    });
                    
                    ui.separator();
                    ui.heading("Results");
                    
                    if !db_tab.query_results.is_empty() {
                        TableBuilder::new(ui)
                            .columns(Column::auto().resizable(true), db_tab.column_names.len())
                            .header(20.0, |mut header| {
                                for name in &db_tab.column_names {
                                    header.col(|ui| {
                                        ui.label(name);
                                    });
                                }
                            })
                            .body(|mut body| {
                                for row in &db_tab.query_results {
                                    body.row(20.0, |mut row_ui| {
                                        for cell in row {
                                            row_ui.col(|ui| {
                                                ui.label(cell);
                                            });
                                        }
                                    });
                                }
                            });
                    } else {
                        ui.label("No results");
                    }
                }
            }
            _ => {
                // This shouldn't happen, but just in case
                ui.centered_and_justified(|ui| {
                    ui.label("No active database connection");
                });
            }
        }
    });
}