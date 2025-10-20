use eframe::egui;
use crate::controller::app_controller::DbenchApp;

pub fn show(app: &mut DbenchApp, ctx: &egui::Context) {
    egui::SidePanel::left("sidebar")
        .resizable(true)
        .default_width(250.0)
        .show(ctx, |ui| {
            ui.heading("Object Explorer");

            // Context menu for adding servers
            if ui.input(|i| i.pointer.secondary_clicked()) {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    app.context_menu_pos = pos;
                    app.show_context_menu = true;
                }
            }

            // Show context menu
            if app.show_context_menu {
                let mut menu_open = true;
                egui::Window::new("Context Menu")
                    .title_bar(false)
                    .resizable(false)
                    .collapsible(false)
                    .fixed_pos(app.context_menu_pos)
                    .open(&mut menu_open)
                    .show(ctx, |ui| {
                        if ui.button("Add Server").clicked() {
                            app.show_add_server = true;
                            app.show_context_menu = false;
                        }
                    });
                if !menu_open {
                    app.show_context_menu = false;
                }
            }

            // Display servers
            ui.label("Servers (right-click to add)");
            
            for (server_idx, server) in app.servers.iter().enumerate() {
                let server_id = egui::Id::new(format!("server_{}", server_idx));

                // Let egui manage open/closed state. When the closure runs it means the header
                // is opened; if we haven't fetched databases yet, enqueue a fetch.
                egui::CollapsingHeader::new(&server.name)
                    .id_source(server_id)
                    .default_open(false)
                    .show(ui, |ui| {
                        if !app.server_databases.contains_key(&server_idx) {
                            app.pending_server_expansions.push(server_idx);
                        }
                        
                        // Show databases count
                        let db_count = app.server_databases.get(&server_idx).map_or(0, |dbs| dbs.len());
                        ui.label(format!("Databases ({})", db_count));
                        
                        // Show database list if available
                        if let Some(databases) = app.server_databases.get(&server_idx) {
                            for database_name in databases.iter() {
                                let db_id = egui::Id::new(format!("server_{}_db_{}", server_idx, database_name));

                                // Count schemas for this database (if fetched)
                                let schema_count = app.database_schemas
                                    .get(&(server_idx, database_name.clone()))
                                    .map(|s| s.len())
                                    .unwrap_or(0);

                                egui::CollapsingHeader::new(database_name)
                                    .id_source(db_id)
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        if !app.database_schemas.contains_key(&(server_idx, database_name.clone())) {
                                            app.pending_database_expansions.push((server_idx, 0, database_name.clone()));
                                        }

                                        ui.label(format!("Schemas ({})", schema_count));

                                        // Show schemas if available
                                        let schemas = app.database_schemas
                                            .get(&(server_idx, database_name.clone()))
                                            .cloned()
                                            .unwrap_or_default();
                                        
                                        for schema_name in schemas.iter() {
                                            let schema_id = egui::Id::new(format!("server_{}_db_{}_schema_{}", server_idx, database_name, schema_name));

                                            // Get table count
                                            let table_count = app.schema_tables
                                                .get(&(server_idx, database_name.clone(), schema_name.clone()))
                                                .map(|tables| tables.len())
                                                .unwrap_or(0);

                                            let schema_label = format!("{} ({})", schema_name, table_count);

                                            egui::CollapsingHeader::new(&schema_label)
                                                .id_source(schema_id)
                                                .default_open(false)
                                                .show(ui, |ui| {
                                                    // If tables not fetched yet, enqueue fetch
                                                    if !app.schema_tables.contains_key(&(server_idx, database_name.clone(), schema_name.clone())) {
                                                        app.pending_schema_expansions_new.push((server_idx, 0, 0, format!("{}/{}", database_name, schema_name)));
                                                    }

                                                    // Show tables if available
                                                    let tables = app.schema_tables
                                                        .get(&(server_idx, database_name.clone(), schema_name.clone()))
                                                        .cloned()
                                                        .unwrap_or_default();

                                                        ui.label(format!("Tables ({})", tables.len()));
                                                        for table_name in tables {
                                                            let resp = ui.label(&table_name).interact(egui::Sense::click());
                                                            // On double-click of a table, request a new tab for it
                                                            if resp.double_clicked() {
                                                                app.pending_inspector_requests.push((server_idx, database_name.clone(), schema_name.clone(), table_name.clone()));
                                                            }
                                                            // Single click currently does nothing (could select)
                                                        }
                                                });
                                        }
                                    });
                            }
                        }
                    });
            }
        });
}
