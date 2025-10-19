use eframe::egui;
use tokio::sync::mpsc;
use std::sync::{Arc, Mutex};
use tokio_postgres::Client;
use crate::model::server::{Server, TableColumn};
use crate::view::{sidebar, main_panel, inspector, add_server_dialog};

#[derive(Default, PartialEq)]
pub enum Tab {
    #[default]
    SqlEditor,
    TableDesigner,
    Dashboard,
}

pub struct DbenchApp {
    pub current_tab: Tab,
    pub sql_query: String,
    pub columns: Vec<TableColumn>,
    pub servers: Vec<Server>,
    pub selected_server: Option<usize>,
    pub client: Option<Arc<Mutex<Option<Client>>>>,
    pub query_results: Vec<Vec<String>>,
    pub column_names: Vec<String>,
    pub is_query_running: bool,
    pub result_tx: mpsc::UnboundedSender<Result<(Vec<String>, Vec<Vec<String>>), String>>,
    pub result_rx: mpsc::UnboundedReceiver<Result<(Vec<String>, Vec<Vec<String>>), String>>,
    pub show_add_server: bool,
    pub new_server: Server,
    pub new_password: String,
}

impl DbenchApp {
    pub fn new(tx: mpsc::UnboundedSender<Result<(Vec<String>, Vec<Vec<String>>), String>>, rx: mpsc::UnboundedReceiver<Result<(Vec<String>, Vec<Vec<String>>), String>>) -> Self {
        Self {
            current_tab: Tab::default(),
            sql_query: String::new(),
            columns: Vec::new(),
            servers: Vec::new(),
            selected_server: None,
            client: None,
            query_results: Vec::new(),
            column_names: Vec::new(),
            is_query_running: false,
            result_tx: tx,
            result_rx: rx,
            show_add_server: false,
            new_server: Server::default(),
            new_password: String::new(),
        }
    }
}

impl eframe::App for DbenchApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());

        // Poll for results
        while let Ok(result) = self.result_rx.try_recv() {
            match result {
                Ok((cols, rows)) => {
                    self.column_names = cols;
                    self.query_results = rows;
                    self.is_query_running = false;
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    self.is_query_running = false;
                }
            }
        }

        // Views
        sidebar::show(self, ctx);
        inspector::show(self, ctx);

        // Footer
        egui::TopBottomPanel::bottom("footer")
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Connection: localhost:5432");
                    ui.label("Query time: 0ms");
                    ui.label("Notifications");
                });
            });

        // Main Workspace
        main_panel::show(self, ctx);

        // Dialogs
        add_server_dialog::show(self, ctx);
    }
}