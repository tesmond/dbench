use eframe::egui;
use egui_plot::{Line, Plot, PlotPoints};
use egui_extras::{TableBuilder, Column};
use crate::controller::app_controller::{DbenchApp, Tab};

pub fn show(app: &mut DbenchApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.horizontal(|ui| {
            if ui.selectable_label(app.current_tab == Tab::SqlEditor, "SQL Editor").clicked() {
                app.current_tab = Tab::SqlEditor;
            }
            if ui.selectable_label(app.current_tab == Tab::TableDesigner, "Table Designer").clicked() {
                app.current_tab = Tab::TableDesigner;
            }
            if ui.selectable_label(app.current_tab == Tab::Dashboard, "Dashboard").clicked() {
                app.current_tab = Tab::Dashboard;
            }
        });

        ui.separator();

        match app.current_tab {
            Tab::SqlEditor => {
                ui.heading("SQL Query Editor");
                ui.text_edit_multiline(&mut app.sql_query);
                if ui.button("Run Query").clicked() && !app.sql_query.is_empty() && !app.is_query_running {
                    // TODO: Implement async query execution
                    ui.label("Query execution not yet implemented");
                }
                if app.is_query_running {
                    ui.label("Running query...");
                }
                ui.separator();
                ui.heading("Results");
                if !app.query_results.is_empty() {
                    TableBuilder::new(ui)
                        .columns(Column::auto().resizable(true), app.column_names.len())
                        .header(20.0, |mut header| {
                            for name in &app.column_names {
                                header.col(|ui| {
                                    ui.label(name);
                                });
                            }
                        })
                        .body(|mut body| {
                            for row in &app.query_results {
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
            Tab::TableDesigner => {
                ui.heading("Visual Table Designer");
                ui.label("Columns:");
                let mut to_remove = None;
                for (i, col) in app.columns.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut col.name);
                        ui.text_edit_singleline(&mut col.data_type);
                        ui.checkbox(&mut col.nullable, "Nullable");
                        if ui.button("Remove").clicked() {
                            to_remove = Some(i);
                        }
                    });
                }
                if let Some(i) = to_remove {
                    app.columns.remove(i);
                }
                if ui.button("Add Column").clicked() {
                    app.columns.push(Default::default());
                }
            }
            Tab::Dashboard => {
                ui.heading("Database Dashboard");
                ui.label("Active Connections: 5");
                ui.label("Cache Hit Rate: 95%");

                let sin: PlotPoints = (0..1000).map(|i| {
                    let x = i as f64 * 0.01;
                    [x, x.sin()]
                }).collect();
                let line = Line::new(sin);
                Plot::new("my_plot")
                    .view_aspect(2.0)
                    .show(ui, |plot_ui| plot_ui.line(line));
            }
        }
    });
}