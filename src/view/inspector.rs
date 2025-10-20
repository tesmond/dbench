use eframe::egui;
use crate::controller::app_controller::DbenchApp;

pub fn show(app: &mut DbenchApp, ctx: &egui::Context) {
    egui::SidePanel::right("inspector")
        .resizable(true)
        .default_width(300.0)
        .show(ctx, |ui| {
            ui.heading("Inspector");

            if let Some((server_idx, db_name, schema_name, table_name)) = &app.inspector_selection {
                // Copy values out so we don't hold an immutable borrow across a mutable call
                let server_idx = *server_idx;
                let db_name = db_name.clone();
                let schema_name = schema_name.clone();
                let table_name = table_name.clone();

                ui.label(format!("Server: {}", app.servers.get(server_idx).map(|s| s.name.clone()).unwrap_or_else(|| "unknown".to_string())));
                ui.label(format!("Database: {}", db_name));
                ui.label(format!("Schema: {}", schema_name));
                ui.separator();
                ui.label(format!("Table: {}", table_name));
                ui.separator();

                // Show column list if available
                if let Some(cols) = app.table_columns.get(&(server_idx, db_name.clone(), schema_name.clone(), table_name.clone())) {
                    ui.label("Columns:");
                    for col in cols {
                        ui.horizontal(|ui| {
                            ui.label(&col.name);
                            ui.label(" : ");
                            ui.label(&col.data_type);
                            if col.nullable { ui.label(" (nullable)"); }
                        });
                    }
                } else {
                    ui.label("Columns: (loading or not fetched)");
                    if ui.button("Fetch columns").clicked() {
                        app.fetch_table_columns(server_idx, &db_name, &schema_name, &table_name);
                    }
                }

                ui.separator();
                // Show sample rows
                if let Some(samples) = app.table_samples.get(&(server_idx, db_name.clone(), schema_name.clone(), table_name.clone())) {
                    ui.label("Sample rows:");
                    for s in samples {
                        ui.label(s);
                    }
                } else {
                    if ui.button("Fetch sample rows").clicked() {
                        app.fetch_table_sample_rows(server_idx, &db_name, &schema_name, &table_name, 10);
                    }
                }

                ui.separator();
                ui.label("Run query on this DB:");
                ui.horizontal(|ui| {
                    if ui.button("SELECT * LIMIT 10").clicked() {
                        // Run a simple sample query; reuse inspector_query_results to show results
                        let q = format!("SELECT * FROM \"{}\".\"{}\" LIMIT 10", schema_name, table_name);
                        // execute by inserting into main query flow - for now use fetch_table_sample_rows as a proxy
                        app.fetch_table_sample_rows(server_idx, &db_name, &schema_name, &table_name, 10);
                    }
                });
            } else {
                ui.label("No table selected.");
                ui.label("Double-click a table in Object Explorer to inspect it.");
            }
        });
}