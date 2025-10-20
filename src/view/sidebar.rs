use eframe::egui;
use std::collections::HashSet;
use crate::controller::app_controller::{DbenchApp, Tab};

pub fn show(app: &mut DbenchApp, ctx: &egui::Context) {
    egui::SidePanel::left("sidebar")
        .resizable(true)
        .default_width(200.0)
        .show(ctx, |ui| {
            // Check for right-click to show context menu
            if ui.input(|i| i.pointer.secondary_clicked()) {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    app.context_menu_pos = pos;
                    app.show_context_menu = true;
                }
            }

            // Show server context menu if triggered
            if app.show_server_context_menu {
                let mut menu_open = true;
                egui::Window::new("Server Context Menu")
                    .title_bar(false)
                    .resizable(false)
                    .collapsible(false)
                    .fixed_pos(app.server_context_menu_pos)
                    .open(&mut menu_open)
                    .show(ctx, |ui| {
                        if ui.button("Connect...").clicked() {
                            if let Some(server_index) = app.selected_server {
                                app.connect_to_database(server_index);
                            }
                            app.show_server_context_menu = false;
                        }
                    });
                if !menu_open {
                    app.show_server_context_menu = false;
                }
            }

            ui.heading("Object Explorer");

            egui::CollapsingHeader::new("Servers")
                .default_open(true)
                .show(ui, |ui| {
                    for i in 0..app.servers.len() {
                        let server = &app.servers[i];
                        
                        // Check if this server has any active connections
                        let server_tabs: Vec<_> = app.database_tabs.iter().enumerate()
                            .filter(|(_, tab)| tab.server_index == i)
                            .collect();
                        
                        if !server_tabs.is_empty() {
                            // Collect all data before the closure to avoid borrowing conflicts
                            let mut connected_databases = Vec::new();
                            let mut available_databases = Vec::new();
                            
                            for (tab_index, _) in &server_tabs {
                                if let Some(db_tab) = app.database_tabs.get(*tab_index) {
                                    if let Some(db_name) = &db_tab.selected_database {
                                        connected_databases.push((*tab_index, db_name.clone()));
                                    }
                                }
                            }
                            
                            if let Some((_, first_tab)) = server_tabs.first() {
                                available_databases = first_tab.available_databases.clone();
                            }
                            
                            let connected_db_names: HashSet<String> = connected_databases.iter()
                                .map(|(_, name)| name.clone())
                                .collect();
                            
                            // Show databases for connected servers
                            egui::CollapsingHeader::new(&server.name)
                                .default_open(true)
                                .show(ui, |ui| {
                                    // Show connected databases
                                    for (tab_index, db_name) in &connected_databases {
                                        let is_selected = matches!(app.current_tab, Tab::Database(idx) if idx == *tab_index);
                                        
                                        // Check if this database is expanded
                                        let is_expanded = if let Some(db_tab) = app.database_tabs.get(*tab_index) {
                                            !db_tab.schemas.is_empty()
                                        } else {
                                            false
                                        };
                                        
                                        if is_expanded {
                                            // Show expanded database with schemas
                                            egui::CollapsingHeader::new(db_name)
                                                .default_open(true)
                                                .show(ui, |ui| {
                                                    if let Some(db_tab) = app.database_tabs.get(*tab_index) {
                                                        eprintln!("DEBUG: Rendering schemas for tab {}, schemas count: {}", tab_index, db_tab.schemas.len());
                                                        for schema_name in &db_tab.schemas {
                                                            eprintln!("DEBUG: Schema: {}", schema_name);
                                                            let schema_expanded = db_tab.expanded_schemas.contains(schema_name);
                                                            eprintln!("DEBUG: Schema {} expanded: {}", schema_name, schema_expanded);
                                                            
                                                            // Always show schema as collapsing header
                                                            // Use id_source to maintain state across frames
                                                            let id = egui::Id::new(format!("schema_{}_{}", tab_index, schema_name));
                                                            let header_open = ui.data_mut(|d| d.get_persisted::<bool>(id).unwrap_or(schema_expanded));
                                                            
                                                            egui::CollapsingHeader::new(schema_name)
                                                                .id_source(id)
                                                                .open(Some(header_open))
                                                                .show(ui, |ui| {
                                                                    if header_open && !schema_expanded {
                                                                        // Mark as expanded on first open
                                                                        eprintln!("DEBUG: Marking schema {} as expanded", schema_name);
                                                                        app.pending_schema_expansions.push((*tab_index, schema_name.clone()));
                                                                    }
                                                                    
                                                                    eprintln!("DEBUG: About to show categories for schema {}", schema_name);
                                                                    // Always show categories when schema is open
                                                                    // Tables category
                                                                    let tables_expanded = db_tab.expanded_categories
                                                                        .get(schema_name)
                                                                        .map_or(false, |cats| cats.contains("Tables"));
                                                                    
                                                                    if tables_expanded {
                                                                        egui::CollapsingHeader::new("Tables")
                                                                            .default_open(true)
                                                                            .show(ui, |ui| {
                                                                                if let Some(tables) = db_tab.schema_tables.get(schema_name) {
                                                                                    for table_name in tables {
                                                                                        ui.label(table_name);
                                                                                    }
                                                                                } else {
                                                                                    ui.label("Loading...");
                                                                                }
                                                                            });
                                                                    } else {
                                                                        if ui.selectable_label(false, "Tables").double_clicked() {
                                                                            app.pending_category_expansions.push((*tab_index, schema_name.clone(), "Tables".to_string()));
                                                                        }
                                                                    }
                                                                    
                                                                    // Indexes category
                                                                    let indexes_expanded = db_tab.expanded_categories
                                                                        .get(schema_name)
                                                                        .map_or(false, |cats| cats.contains("Indexes"));
                                                                    
                                                                    if indexes_expanded {
                                                                        egui::CollapsingHeader::new("Indexes")
                                                                            .default_open(true)
                                                                            .show(ui, |ui| {
                                                                                if let Some(indexes) = db_tab.schema_indexes.get(schema_name) {
                                                                                    for index_name in indexes {
                                                                                        ui.label(index_name);
                                                                                    }
                                                                                } else {
                                                                                    ui.label("Loading...");
                                                                                }
                                                                            });
                                                                    } else {
                                                                        if ui.selectable_label(false, "Indexes").double_clicked() {
                                                                            app.pending_category_expansions.push((*tab_index, schema_name.clone(), "Indexes".to_string()));
                                                                        }
                                                                    }
                                                                    
                                                                    // Stored Procedures category
                                                                    let procedures_expanded = db_tab.expanded_categories
                                                                        .get(schema_name)
                                                                        .map_or(false, |cats| cats.contains("Stored Procedures"));
                                                                    
                                                                    if procedures_expanded {
                                                                        egui::CollapsingHeader::new("Stored Procedures")
                                                                            .default_open(true)
                                                                            .show(ui, |ui| {
                                                                                if let Some(procedures) = db_tab.schema_procedures.get(schema_name) {
                                                                                    for proc_name in procedures {
                                                                                        ui.label(proc_name);
                                                                                    }
                                                                                } else {
                                                                                    ui.label("Loading...");
                                                                                }
                                                                            });
                                                                    } else {
                                                                        if ui.selectable_label(false, "Stored Procedures").double_clicked() {
                                                                            app.pending_category_expansions.push((*tab_index, schema_name.clone(), "Stored Procedures".to_string()));
                                                                        }
                                                                    }
                                                                });
                                                        }
                                                    }
                                                });
                                        } else {
                                            // Database not expanded, show as selectable
                                            if ui.selectable_label(is_selected, db_name).double_clicked() {
                                                app.current_tab = Tab::Database(*tab_index);
                                                // Mark as expanded (schemas should be fetched already)
                                            }
                                        }
                                    }
                                    
                                    // Show available databases that aren't connected yet
                                    for db_name in &available_databases {
                                        if !connected_db_names.contains(db_name) {
                                            if ui.selectable_label(false, format!("{} (not connected)", db_name)).clicked() {
                                                app.connect_to_database_with_db(i, Some(db_name.clone()));
                                            }
                                        }
                                    }
                                });
                        } else {
                            // Show server name for unconnected servers
                            let response = ui.selectable_label(app.selected_server == Some(i), &server.name);
                            
                            // Handle double-click
                            if response.double_clicked() {
                                app.connect_to_database(i);
                            }
                            
                            // Handle right-click for context menu
                            if response.secondary_clicked() {
                                app.selected_server = Some(i);
                                app.show_server_context_menu = true;
                                if let Some(pos) = ui.input(|input| input.pointer.interact_pos()) {
                                    app.server_context_menu_pos = pos;
                                }
                            }
                            
                            if response.clicked() {
                                app.selected_server = Some(i);
                            }
                        }
                    }
                });

            // Remove Connection section
            // Remove Databases section
        });
}