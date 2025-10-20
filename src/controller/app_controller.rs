use eframe::egui;
use tokio::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::collections::HashSet;
use tokio_postgres::Client;
use crate::model::server::{Server, TableColumn};
use crate::view::{sidebar_new, main_panel, inspector, add_server_dialog};

#[derive(Default, PartialEq, Clone, Copy)]
pub enum Tab {
    #[default]
    SqlEditor,
    TableDesigner,
    Dashboard,
    Database(usize), // Index of the database connection
}

#[derive(Clone)]
pub struct DatabaseTab {
    pub server_index: usize,
    pub server_name: String,
    pub available_databases: Vec<String>,
    pub selected_database: Option<String>,
    pub schemas: Vec<String>,
    pub schema_tables: std::collections::HashMap<String, Vec<String>>,
    pub schema_indexes: std::collections::HashMap<String, Vec<String>>,
    pub schema_procedures: std::collections::HashMap<String, Vec<String>>,
    pub expanded_schemas: std::collections::HashSet<String>,
    pub expanded_categories: std::collections::HashMap<String, std::collections::HashSet<String>>,
    pub sql_query: String,
    pub query_results: Vec<Vec<String>>,
    pub column_names: Vec<String>,
    pub is_query_running: bool,
    pub client: Option<Arc<Mutex<Option<Arc<tokio_postgres::Client>>>>>,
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
    pub show_context_menu: bool,
    pub context_menu_pos: egui::Pos2,
    pub database_tabs: Vec<DatabaseTab>,
    pub show_server_context_menu: bool,
    pub server_context_menu_pos: egui::Pos2,
    pub pending_schema_expansions: Vec<(usize, String)>, // (tab_index, schema_name)
    pub pending_category_expansions: Vec<(usize, String, String)>, // (tab_index, schema_name, category)
    // New hierarchical structure
    pub server_databases: std::collections::HashMap<usize, Vec<String>>,
    pub database_schemas: std::collections::HashMap<(usize, String), Vec<String>>, // (server_idx, database_name) -> schemas
    pub schema_tables: std::collections::HashMap<(usize, String, String), Vec<String>>, // (server_idx, database_name, schema_name) -> tables
    pub pending_server_expansions: Vec<usize>,
    pub pending_database_expansions: Vec<(usize, usize, String)>,
    pub pending_schema_expansions_new: Vec<(usize, usize, usize, String)>,
    pub pending_schema_tabs: Vec<(usize, usize, usize, String)>,
    // Inspector state
    pub inspector_selection: Option<(usize, String, String, String)>, // (server_idx, db_name, schema_name, table_name)
    pub pending_inspector_requests: Vec<(usize, String, String, String)>,
    // Table inspector data
    pub table_columns: std::collections::HashMap<(usize, String, String, String), Vec<TableColumn>>,
    pub table_samples: std::collections::HashMap<(usize, String, String, String), Vec<String>>,
    pub inspector_query_columns: Vec<String>,
    pub inspector_query_results: Vec<Vec<String>>,
}

impl DbenchApp {
    pub fn new(tx: mpsc::UnboundedSender<Result<(Vec<String>, Vec<Vec<String>>), String>>, rx: mpsc::UnboundedReceiver<Result<(Vec<String>, Vec<Vec<String>>), String>>) -> Self {
        let servers = Server::load_servers();
        Self {
            current_tab: Tab::default(),
            sql_query: String::new(),
            columns: Vec::new(),
            servers,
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
            show_context_menu: false,
            context_menu_pos: egui::Pos2::ZERO,
            database_tabs: Vec::new(),
            show_server_context_menu: false,
            server_context_menu_pos: egui::Pos2::ZERO,
            pending_schema_expansions: Vec::new(),
            pending_category_expansions: Vec::new(),
            server_databases: std::collections::HashMap::new(),
            database_schemas: std::collections::HashMap::new(),
            schema_tables: std::collections::HashMap::new(),
            pending_server_expansions: Vec::new(),
            pending_database_expansions: Vec::new(),
            pending_schema_expansions_new: Vec::new(),
            pending_schema_tabs: Vec::new(),
            inspector_selection: None,
            pending_inspector_requests: Vec::new(),
            table_columns: std::collections::HashMap::new(),
            table_samples: std::collections::HashMap::new(),
            inspector_query_columns: Vec::new(),
            inspector_query_results: Vec::new(),
        }
    }
}

impl DbenchApp {
    pub fn connect_to_database(&mut self, server_index: usize) {
        self.connect_to_database_with_db(server_index, None);
    }

    pub fn connect_to_database_with_db(&mut self, server_index: usize, database: Option<String>) {
        if server_index >= self.servers.len() {
            return;
        }

        let server = &self.servers[server_index];
        
        // Check if we already have a tab for this server and database combination
        if let Some(existing_tab_index) = self.database_tabs.iter().position(|tab| 
            tab.server_index == server_index && tab.selected_database == database
        ) {
            self.current_tab = Tab::Database(existing_tab_index);
            return;
        }

        // Try to get password from keyring
        if let Ok(entry) = keyring::Entry::new("dbench", &server.user) {
            if let Ok(password) = entry.get_password() {
                let conn_str = if let Some(db_name) = &database {
                    format!("host={} port={} user={} password={} dbname={}", server.host, server.port, server.user, password, db_name)
                } else {
                    // Connect to default postgres database to get database list
                    format!("host={} port={} user={} password={} dbname=postgres", server.host, server.port, server.user, password)
                };
                let client_arc = Arc::new(Mutex::new(None));
                let tx = self.result_tx.clone();
                
                let tab_index = self.database_tabs.len();
                self.database_tabs.push(DatabaseTab {
                    server_index,
                    server_name: server.name.clone(),
                    available_databases: Vec::new(),
                    selected_database: database.clone(),
                    schemas: Vec::new(),
                    schema_tables: std::collections::HashMap::new(),
                    schema_indexes: std::collections::HashMap::new(),
                    schema_procedures: std::collections::HashMap::new(),
                    expanded_schemas: std::collections::HashSet::new(),
                    expanded_categories: std::collections::HashMap::new(),
                    sql_query: String::new(),
                    query_results: Vec::new(),
                    column_names: Vec::new(),
                    is_query_running: false,
                    client: Some(Arc::clone(&client_arc)),
                });
                
                self.current_tab = Tab::Database(tab_index);
                
                let tx_clone = tx.clone();
                let client_arc_for_databases = Arc::clone(&client_arc);
                
                tokio::spawn(async move {
                    match tokio_postgres::connect(&conn_str, tokio_postgres::NoTls).await {
                        Ok((client, connection)) => {
                            let client_arc = Arc::new(client);
                            tokio::spawn(async move {
                                if let Err(e) = connection.await {
                                    let _ = tx_clone.send(Err(format!("connection error: {}", e)));
                                }
                            });
                            *client_arc_for_databases.lock().unwrap() = Some(Arc::clone(&client_arc));
                            
                            // Only fetch databases if we connected to the default database
                            if database.is_none() {
                                match client_arc.query("SELECT datname FROM pg_database WHERE datistemplate = false ORDER BY datname", &[]).await {
                                    Ok(rows) => {
                                        let mut databases = Vec::new();
                                        for row in rows {
                                            let db_name: String = row.get(0);
                                            databases.push(db_name);
                                        }
                                        
                                        let _ = tx.send(Ok((vec!["databases".to_string()], vec![databases])));
                                    }
                                    Err(e) => {
                                        let _ = tx.send(Err(format!("Failed to fetch databases: {}", e)));
                                    }
                                }
                            } else {
                                // Fetch schemas for the connected database
                                match client_arc.query("SELECT schema_name FROM information_schema.schemata WHERE schema_name NOT IN ('information_schema', 'pg_catalog', 'pg_toast') ORDER BY schema_name", &[]).await {
                                    Ok(rows) => {
                                        let mut schemas = Vec::new();
                                        for row in rows {
                                            let schema_name: String = row.get(0);
                                            schemas.push(schema_name);
                                        }
                                        
                                        let _ = tx.send(Ok((vec![format!("schemas_{}", tab_index)], vec![schemas])));
                                    }
                                    Err(e) => {
                                        let _ = tx.send(Err(format!("Failed to fetch schemas: {}", e)));
                                    }
                                }
                            }
                            
                            let _ = tx.send(Ok((vec![], vec![])));
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("connect error: {}", e)));
                        }
                    }
                });
            } else {
                let _ = self.result_tx.send(Err("Password not found in credential store".to_string()));
            }
        }
    }

    pub fn fetch_schema_tables(&mut self, tab_index: usize, schema_name: &str) {
        if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
            if let Some(client_arc) = &db_tab.client {
                let schema_name = schema_name.to_string();
                let client_arc_clone = Arc::clone(client_arc);
                let tx = self.result_tx.clone();
                
                tokio::spawn(async move {
                    let client_arc = {
                        let guard = client_arc_clone.lock().unwrap();
                        guard.as_ref().unwrap().clone()
                    };
                    
                    match client_arc.query(
                        "SELECT table_name FROM information_schema.tables WHERE table_schema = $1 AND table_type = 'BASE TABLE' ORDER BY table_name",
                        &[&schema_name]
                    ).await {
                        Ok(rows) => {
                            let mut tables = Vec::new();
                            for row in rows {
                                let table_name: String = row.get(0);
                                tables.push(table_name);
                            }
                            
                            let _ = tx.send(Ok((vec![format!("tables_{}_{}", schema_name, tab_index)], vec![tables])));
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("Failed to fetch tables for schema {}: {}", schema_name, e)));
                        }
                    }
                });
            }
        }
    }

    pub fn fetch_schema_indexes(&mut self, tab_index: usize, schema_name: &str) {
        if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
            if let Some(client_arc) = &db_tab.client {
                let schema_name = schema_name.to_string();
                let client_arc_clone = Arc::clone(client_arc);
                let tx = self.result_tx.clone();
                
                tokio::spawn(async move {
                    let client_arc = {
                        let guard = client_arc_clone.lock().unwrap();
                        guard.as_ref().unwrap().clone()
                    };
                    
                    match client_arc.query(
                        "SELECT indexname FROM pg_indexes WHERE schemaname = $1 ORDER BY indexname",
                        &[&schema_name]
                    ).await {
                        Ok(rows) => {
                            let mut indexes = Vec::new();
                            for row in rows {
                                let index_name: String = row.get(0);
                                indexes.push(index_name);
                            }
                            
                            let _ = tx.send(Ok((vec![format!("indexes_{}_{}", schema_name, tab_index)], vec![indexes])));
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("Failed to fetch indexes for schema {}: {}", schema_name, e)));
                        }
                    }
                });
            }
        }
    }

    pub fn fetch_schema_procedures(&mut self, tab_index: usize, schema_name: &str) {
        if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
            if let Some(client_arc) = &db_tab.client {
                let schema_name = schema_name.to_string();
                let client_arc_clone = Arc::clone(client_arc);
                let tx = self.result_tx.clone();
                
                tokio::spawn(async move {
                    let client_arc = {
                        let guard = client_arc_clone.lock().unwrap();
                        guard.as_ref().unwrap().clone()
                    };
                    
                    match client_arc.query(
                        "SELECT routine_name FROM information_schema.routines WHERE routine_schema = $1 AND routine_type = 'PROCEDURE' ORDER BY routine_name",
                        &[&schema_name]
                    ).await {
                        Ok(rows) => {
                            let mut procedures = Vec::new();
                            for row in rows {
                                let proc_name: String = row.get(0);
                                procedures.push(proc_name);
                            }
                            
                            let _ = tx.send(Ok((vec![format!("procedures_{}_{}", schema_name, tab_index)], vec![procedures])));
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("Failed to fetch procedures for schema {}: {}", schema_name, e)));
                        }
                    }
                });
            }
        }
    }

    pub fn close_database_tab(&mut self, tab_index: usize) {
        if tab_index < self.database_tabs.len() {
            self.database_tabs.remove(tab_index);
            
            // Adjust current tab if necessary
            if let Tab::Database(current_index) = self.current_tab {
                if current_index == tab_index {
                    self.current_tab = Tab::SqlEditor;
                } else if current_index > tab_index {
                    self.current_tab = Tab::Database(current_index - 1);
                }
            }
        }
    }

    // New methods for hierarchical structure
    pub fn fetch_server_databases(&mut self, server_index: usize) {
        if server_index >= self.servers.len() {
            return;
        }

        let server = &self.servers[server_index];
        
        // Try to get password from keyring
        if let Ok(entry) = keyring::Entry::new("dbench", &server.user) {
            if let Ok(password) = entry.get_password() {
                // Connect to postgres database to get list of all databases
                let conn_str = format!("host={} port={} user={} password={} dbname=postgres", server.host, server.port, server.user, password);
                let tx = self.result_tx.clone();
                let server_index_clone = server_index;
                
                tokio::spawn(async move {
                    match tokio_postgres::connect(&conn_str, tokio_postgres::NoTls).await {
                        Ok((client, connection)) => {
                            let tx_clone = tx.clone();
                            tokio::spawn(async move {
                                if let Err(e) = connection.await {
                                    let _ = tx_clone.send(Err(format!("connection error: {}", e)));
                                }
                            });
                            
                            // Fetch databases
                            match client.query("SELECT datname FROM pg_database WHERE datistemplate = false ORDER BY datname", &[]).await {
                                Ok(rows) => {
                                    let mut databases = Vec::new();
                                    for row in rows {
                                        let db_name: String = row.get(0);
                                        databases.push(db_name);
                                    }
                                    
                                    let _ = tx.send(Ok((vec![format!("server_dbs_{}", server_index_clone)], vec![databases])));
                                }
                                Err(e) => {
                                    let _ = tx.send(Err(format!("Failed to fetch databases: {}", e)));
                                }
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("connect error: {}", e)));
                        }
                    }
                });
            }
        }
    }

    pub fn fetch_database_schemas(&mut self, server_index: usize, database_name: &str) {
        if server_index >= self.servers.len() {
            return;
        }

        let server = &self.servers[server_index];
        
        if let Ok(entry) = keyring::Entry::new("dbench", &server.user) {
            if let Ok(password) = entry.get_password() {
                let conn_str = format!("host={} port={} user={} password={} dbname={}", server.host, server.port, server.user, password, database_name);
                let tx = self.result_tx.clone();
                let server_idx = server_index;
                let db_name = database_name.to_string();
                
                tokio::spawn(async move {
                    match tokio_postgres::connect(&conn_str, tokio_postgres::NoTls).await {
                        Ok((client, connection)) => {
                            let tx_clone = tx.clone();
                            tokio::spawn(async move {
                                if let Err(e) = connection.await {
                                    let _ = tx_clone.send(Err(format!("connection error: {}", e)));
                                }
                            });
                            
                            // Fetch schemas
                            match client.query("SELECT schema_name FROM information_schema.schemata WHERE schema_name NOT IN ('information_schema', 'pg_catalog', 'pg_toast') ORDER BY schema_name", &[]).await {
                                Ok(rows) => {
                                    let mut schemas = Vec::new();
                                    for row in rows {
                                        let schema_name: String = row.get(0);
                                        schemas.push(schema_name);
                                    }
                                    
                                    // Format: "db_schemas_<server_idx>|<db_name>"
                                    let _ = tx.send(Ok((vec![format!("db_schemas_{}|{}", server_idx, db_name)], vec![schemas])));
                                }
                                Err(e) => {
                                    let _ = tx.send(Err(format!("Failed to fetch schemas: {}", e)));
                                }
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("connect error: {}", e)));
                        }
                    }
                });
            }
        }
    }

    pub fn fetch_schema_tables_new(&mut self, server_index: usize, database_name: &str, schema_name: &str) {
        if server_index >= self.servers.len() {
            return;
        }

        let server = &self.servers[server_index];
        
        if let Ok(entry) = keyring::Entry::new("dbench", &server.user) {
            if let Ok(password) = entry.get_password() {
                let conn_str = format!("host={} port={} user={} password={} dbname={}", server.host, server.port, server.user, password, database_name);
                let tx = self.result_tx.clone();
                let server_idx = server_index;
                let db_name = database_name.to_string();
                let schema = schema_name.to_string();
                
                tokio::spawn(async move {
                    match tokio_postgres::connect(&conn_str, tokio_postgres::NoTls).await {
                        Ok((client, connection)) => {
                            let tx_clone = tx.clone();
                            tokio::spawn(async move {
                                if let Err(e) = connection.await {
                                    let _ = tx_clone.send(Err(format!("connection error: {}", e)));
                                }
                            });
                            
                            // Fetch tables
                            match client.query(
                                "SELECT table_name FROM information_schema.tables WHERE table_schema = $1 AND table_type = 'BASE TABLE' ORDER BY table_name",
                                &[&schema]
                            ).await {
                                Ok(rows) => {
                                    let mut tables = Vec::new();
                                    for row in rows {
                                        let table_name: String = row.get(0);
                                        tables.push(table_name);
                                    }
                                    
                                    // Format: "schema_tables_<server_idx>|<db_name>|<schema_name>"
                                    let _ = tx.send(Ok((vec![format!("schema_tables_{}|{}|{}", server_idx, db_name, schema)], vec![tables])));
                                }
                                Err(e) => {
                                    let _ = tx.send(Err(format!("Failed to fetch tables: {}", e)));
                                }
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("connect error: {}", e)));
                        }
                    }
                });
            }
        }
    }

    pub fn fetch_table_columns(&mut self, server_index: usize, database_name: &str, schema_name: &str, table_name: &str) {
        if server_index >= self.servers.len() {
            return;
        }
        let server = &self.servers[server_index];
        if let Ok(entry) = keyring::Entry::new("dbench", &server.user) {
            if let Ok(password) = entry.get_password() {
                let conn_str = format!("host={} port={} user={} password={} dbname={}", server.host, server.port, server.user, password, database_name);
                let tx = self.result_tx.clone();
                let s_idx = server_index;
                let db = database_name.to_string();
                let schema = schema_name.to_string();
                let tbl = table_name.to_string();

                tokio::spawn(async move {
                    match tokio_postgres::connect(&conn_str, tokio_postgres::NoTls).await {
                        Ok((client, connection)) => {
                            let tx_clone = tx.clone();
                            tokio::spawn(async move {
                                if let Err(e) = connection.await {
                                    let _ = tx_clone.send(Err(format!("connection error: {}", e)));
                                }
                            });

                            // Query column metadata
                            let q = "SELECT column_name, data_type, is_nullable FROM information_schema.columns WHERE table_schema = $1 AND table_name = $2 ORDER BY ordinal_position";
                            match client.query(q, &[&schema, &tbl]).await {
                                Ok(rows) => {
                                    // We'll encode the response tag so the receiver knows it's columns: "inspector_cols_<s_idx>|<db>|<schema>|<table>"
                                    let mut cols = Vec::new();
                                    for row in rows {
                                        let col_name: String = row.get(0);
                                        let data_type: String = row.get(1);
                                        let is_nullable: String = row.get(2);
                                        cols.push(format!("{}|{}|{}", col_name, data_type, is_nullable));
                                    }
                                    let tag = format!("inspector_cols_{}|{}|{}|{}", s_idx, db, schema, tbl);
                                    let _ = tx.send(Ok((vec![tag], vec![cols])));
                                }
                                Err(e) => {
                                    let _ = tx.send(Err(format!("Failed to fetch table columns: {}", e)));
                                }
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("connect error: {}", e)));
                        }
                    }
                });
            }
        }
    }

    pub fn fetch_table_sample_rows(&mut self, server_index: usize, database_name: &str, schema_name: &str, table_name: &str, limit: usize) {
        if server_index >= self.servers.len() {
            return;
        }
        let server = &self.servers[server_index];
        if let Ok(entry) = keyring::Entry::new("dbench", &server.user) {
            if let Ok(password) = entry.get_password() {
                let conn_str = format!("host={} port={} user={} password={} dbname={}", server.host, server.port, server.user, password, database_name);
                let tx = self.result_tx.clone();
                let s_idx = server_index;
                let db = database_name.to_string();
                let schema = schema_name.to_string();
                let tbl = table_name.to_string();

                tokio::spawn(async move {
                    match tokio_postgres::connect(&conn_str, tokio_postgres::NoTls).await {
                        Ok((client, connection)) => {
                            let tx_clone = tx.clone();
                            tokio::spawn(async move {
                                if let Err(e) = connection.await {
                                    let _ = tx_clone.send(Err(format!("connection error: {}", e)));
                                }
                            });

                            let q = format!("SELECT * FROM \"{}\".\"{}\" LIMIT {}", schema, tbl, limit);
                            match client.query(&q, &[]).await {
                                Ok(rows) => {
                                    // For simplicity, convert each row to a '|' separated string of text values
                                    let mut samples = Vec::new();
                                    for row in rows {
                                        let mut vals = Vec::new();
                                        for (i, col) in row.columns().iter().enumerate() {
                                            let v: Result<String, _> = row.try_get(i);
                                            match v {
                                                Ok(s) => vals.push(s),
                                                Err(_) => vals.push("<binary>".to_string()),
                                            }
                                        }
                                        samples.push(vals.join(" | "));
                                    }
                                    let tag = format!("inspector_samples_{}|{}|{}|{}", s_idx, db, schema, tbl);
                                    let _ = tx.send(Ok((vec![tag], vec![samples])));
                                }
                                Err(e) => {
                                    let _ = tx.send(Err(format!("Failed to fetch sample rows: {}", e)));
                                }
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Err(format!("connect error: {}", e)));
                        }
                    }
                });
            }
        }
    }
}

impl eframe::App for DbenchApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());

        // Process pending server expansions (fetch databases)
        for server_idx in std::mem::take(&mut self.pending_server_expansions) {
            self.fetch_server_databases(server_idx);
        }

        // Process pending database expansions (fetch schemas)
        for (server_idx, db_idx, database_name) in std::mem::take(&mut self.pending_database_expansions) {
            self.fetch_database_schemas(server_idx, &database_name);
        }

        // Process pending schema expansions (fetch tables)
        for (server_idx, _, _, schema_info) in std::mem::take(&mut self.pending_schema_expansions_new) {
            // schema_info format is "database_name/schema_name"
            if let Some(slash_idx) = schema_info.find('/') {
                let database_name = &schema_info[..slash_idx];
                let schema_name = &schema_info[slash_idx + 1..];
                self.fetch_schema_tables_new(server_idx, database_name, schema_name);
            }
        }

        // Process pending inspector requests (open inspector for table)
        for (server_idx, db_name, schema_name, table_name) in std::mem::take(&mut self.pending_inspector_requests) {
            // Ensure we have a tab for the database
            let tab_index = if let Some(idx) = self.database_tabs.iter().position(|tab|
                tab.server_index == server_idx && tab.selected_database.as_ref().map(|s| s == &db_name).unwrap_or(false)
            ) {
                idx
            } else {
                // Create and connect a new DB tab
                let idx = self.database_tabs.len();
                self.connect_to_database_with_db(server_idx, Some(db_name.clone()));
                idx
            };

            // Switch to DB tab
            self.current_tab = Tab::Database(tab_index);

            // If we already have the tables for schema, and the table exists, set inspector_selection now
            if let Some(tables) = self.schema_tables.get(&(server_idx, db_name.clone(), schema_name.clone())) {
                if tables.iter().any(|t| t == &table_name) {
                    self.inspector_selection = Some((server_idx, db_name.clone(), schema_name.clone(), table_name.clone()));
                    continue;
                }
            }

            // Otherwise, request tables for this schema and re-queue an inspector request to check later
            self.fetch_schema_tables_new(server_idx, &db_name, &schema_name);
            // Re-add to pending_inspector_requests so we try again once the result arrives
            self.pending_inspector_requests.push((server_idx, db_name.clone(), schema_name.clone(), table_name.clone()));
        }

        // Process pending schema tabs (create tab when schema is double-clicked)
        for (server_idx, _db_idx, _schema_idx, payload) in std::mem::take(&mut self.pending_schema_tabs) {
            // payload formats supported:
            // - "database/schema"  (schema tab)
            // - "database/schema/table"  (table tab)
            let parts: Vec<&str> = payload.split('/').collect();
            if parts.len() >= 2 {
                let database_name = parts[0].to_string();
                let schema_name = parts[1].to_string();

                // Ensure we have a database tab for this server+database
                let existing_tab = self.database_tabs.iter().position(|tab|
                    tab.server_index == server_idx && tab.selected_database.as_ref().map(|s| s == &database_name).unwrap_or(false)
                );

                let tab_index = if let Some(idx) = existing_tab {
                    idx
                } else {
                    // Create a new database tab and connect to the database
                    let tab_index = self.database_tabs.len();
                    self.connect_to_database_with_db(server_idx, Some(database_name.clone()));
                    // connect_to_database_with_db pushes a DatabaseTab and sets current_tab;
                    // it sets current_tab to the new tab index, but we still return the index we expect
                    tab_index
                };

                // Switch to the tab
                self.current_tab = Tab::Database(tab_index);

                // If it's a table payload, we may want to open a table inspector later.
                if parts.len() >= 3 {
                    let table_name = parts[2].to_string();
                    // For now: mark schema as expanded in that tab and request tables if missing
                    if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                        db_tab.expanded_schemas.insert(schema_name.clone());
                        if !db_tab.schema_tables.contains_key(&schema_name) {
                            // We don't have the client filled here necessarily; the fetch will happen via pending expansions
                            // Queue a legacy pending expansion for the tab (if desired)
                            self.pending_schema_expansions.push((tab_index, schema_name.clone()));
                        }
                    }
                } else {
                    // Schema-only double-click: expand schema in the tab
                    if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                        db_tab.expanded_schemas.insert(schema_name.clone());
                        if !db_tab.schema_tables.contains_key(&schema_name) {
                            self.pending_schema_expansions.push((tab_index, schema_name.clone()));
                        }
                    }
                }
            }
        }

        // Process pending expansions (legacy)
        for (tab_index, schema_name) in std::mem::take(&mut self.pending_schema_expansions) {
            if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                db_tab.expanded_schemas.insert(schema_name);
            }
        }
        
        for (tab_index, schema_name, category) in std::mem::take(&mut self.pending_category_expansions) {
            if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                db_tab.expanded_categories
                    .entry(schema_name.clone())
                    .or_insert_with(HashSet::new)
                    .insert(category.clone());
                
                // Fetch the data based on category
                match category.as_str() {
                    "Tables" => self.fetch_schema_tables(tab_index, &schema_name),
                    "Indexes" => self.fetch_schema_indexes(tab_index, &schema_name),
                    "Stored Procedures" => self.fetch_schema_procedures(tab_index, &schema_name),
                    _ => {}
                }
            }
        }
        while let Ok(result) = self.result_rx.try_recv() {
            match result {
                Ok((cols, rows)) => {
                    // Handle new hierarchy - server databases
                    if cols.len() == 1 && cols[0].starts_with("server_dbs_") && !rows.is_empty() && !rows[0].is_empty() {
                        let server_idx_str = &cols[0][11..]; // Remove "server_dbs_" prefix
                        if let Ok(server_idx) = server_idx_str.parse::<usize>() {
                            self.server_databases.insert(server_idx, rows[0].clone());
                        }
                    }
                    // Handle new hierarchy - database schemas
                    else if cols.len() == 1 && cols[0].starts_with("db_schemas_") && !rows.is_empty() && !rows[0].is_empty() {
                        // Format: "db_schemas_<server_idx>|<db_name>"
                        let msg = &cols[0][11..]; // Remove "db_schemas_" prefix
                        if let Some(pipe_idx) = msg.find('|') {
                            if let Ok(server_idx) = msg[..pipe_idx].parse::<usize>() {
                                let db_name = msg[pipe_idx + 1..].to_string();
                                self.database_schemas.insert((server_idx, db_name), rows[0].clone());
                            }
                        }
                    }
                    // Handle new hierarchy - schema tables
                    else if cols.len() == 1 && cols[0].starts_with("schema_tables_") && !rows.is_empty() && !rows[0].is_empty() {
                        // Format: "schema_tables_<server_idx>|<db_name>|<schema_name>"
                        let msg = &cols[0][14..]; // Remove "schema_tables_" prefix
                        let parts: Vec<&str> = msg.split('|').collect();
                        if parts.len() >= 3 {
                                if let Ok(server_idx) = parts[0].parse::<usize>() {
                                let db_name = parts[1].to_string();
                                let schema_name = parts[2].to_string();
                                let tables = rows[0].clone();
                                self.schema_tables.insert((server_idx, db_name.clone(), schema_name.clone()), tables.clone());

                                // Check pending inspector requests to auto-open if a requested table is present
                                let mut fulfilled_indices = Vec::new();
                                for (i, (p_server_idx, p_db, p_schema, p_table)) in self.pending_inspector_requests.iter().enumerate() {
                                    if *p_server_idx == server_idx && *p_db == db_name && *p_schema == schema_name {
                                        if tables.iter().any(|t| t == p_table) {
                                            // Set inspector selection
                                            self.inspector_selection = Some((*p_server_idx, p_db.clone(), p_schema.clone(), p_table.clone()));
                                            fulfilled_indices.push(i);
                                        }
                                    }
                                }
                                // Remove fulfilled pending requests (by index, reverse order)
                                for idx in fulfilled_indices.into_iter().rev() {
                                    self.pending_inspector_requests.remove(idx);
                                }
                            }
                        }
                    }
                    // Inspector columns response
                    else if cols.len() == 1 && cols[0].starts_with("inspector_cols_") && !rows.is_empty() && !rows[0].is_empty() {
                        let msg = &cols[0][15..]; // remove prefix
                        let parts: Vec<&str> = msg.split('|').collect();
                        if parts.len() >= 4 {
                            if let Ok(server_idx) = parts[0].parse::<usize>() {
                                let db_name = parts[1].to_string();
                                let schema_name = parts[2].to_string();
                                let table_name = parts[3].to_string();
                                // rows[0] contains strings like "col|type|nullable"
                                let mut cols_meta = Vec::new();
                                for colstr in &rows[0] {
                                    let parts: Vec<&str> = colstr.split('|').collect();
                                    let name = parts.get(0).map(|s| s.to_string()).unwrap_or_default();
                                    let data_type = parts.get(1).map(|s| s.to_string()).unwrap_or_default();
                                    let nullable = parts.get(2).map(|s| s == &"YES").unwrap_or(false);
                                    cols_meta.push(TableColumn { name, data_type, nullable });
                                }
                                self.table_columns.insert((server_idx, db_name.clone(), schema_name.clone(), table_name.clone()), cols_meta);
                            }
                        }
                    }
                    // Inspector sample rows response
                    else if cols.len() == 1 && cols[0].starts_with("inspector_samples_") && !rows.is_empty() && !rows[0].is_empty() {
                        let msg = &cols[0][17..]; // remove prefix
                        let parts: Vec<&str> = msg.split('|').collect();
                        if parts.len() >= 4 {
                            if let Ok(server_idx) = parts[0].parse::<usize>() {
                                let db_name = parts[1].to_string();
                                let schema_name = parts[2].to_string();
                                let table_name = parts[3].to_string();
                                let samples = rows[0].clone();
                                self.table_samples.insert((server_idx, db_name, schema_name, table_name), samples);
                            }
                        }
                    }
                    // Handle database list response (legacy)
                    else if cols.len() == 1 && cols[0] == "databases" && !rows.is_empty() && !rows[0].is_empty() {
                        if let Tab::Database(tab_index) = self.current_tab {
                            if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                                db_tab.available_databases = rows[0].clone();
                                // Auto-select the first database if available
                                if !db_tab.available_databases.is_empty() {
                                    db_tab.selected_database = Some(db_tab.available_databases[0].clone());
                                }
                            }
                        }
                    } 
                    // Handle schema list response (legacy)
                    else if cols.len() == 1 && cols[0].starts_with("schemas_") && !rows.is_empty() && !rows[0].is_empty() {
                        let tab_index_str = &cols[0][8..]; // Remove "schemas_" prefix
                        if let Ok(tab_index) = tab_index_str.parse::<usize>() {
                            if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                                db_tab.schemas = rows[0].clone();
                            }
                        }
                    }
                    // Handle tables response (legacy)
                    else if cols.len() == 1 && cols[0].starts_with("tables_") && !rows.is_empty() && !rows[0].is_empty() {
                        let parts: Vec<&str> = cols[0].split('_').collect();
                        if parts.len() >= 3 {
                            let schema_name = parts[1];
                            let tab_index_str = parts[2];
                            if let Ok(tab_index) = tab_index_str.parse::<usize>() {
                                if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                                    db_tab.schema_tables.insert(schema_name.to_string(), rows[0].clone());
                                }
                            }
                        }
                    }
                    // Handle indexes response (legacy)
                    else if cols.len() == 1 && cols[0].starts_with("indexes_") && !rows.is_empty() && !rows[0].is_empty() {
                        let parts: Vec<&str> = cols[0].split('_').collect();
                        if parts.len() >= 3 {
                            let schema_name = parts[1];
                            let tab_index_str = parts[2];
                            if let Ok(tab_index) = tab_index_str.parse::<usize>() {
                                if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                                    db_tab.schema_indexes.insert(schema_name.to_string(), rows[0].clone());
                                }
                            }
                        }
                    }
                    // Handle procedures response (legacy)
                    else if cols.len() == 1 && cols[0].starts_with("procedures_") && !rows.is_empty() && !rows[0].is_empty() {
                        let parts: Vec<&str> = cols[0].split('_').collect();
                        if parts.len() >= 3 {
                            let schema_name = parts[1];
                            let tab_index_str = parts[2];
                            if let Ok(tab_index) = tab_index_str.parse::<usize>() {
                                if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                                    db_tab.schema_procedures.insert(schema_name.to_string(), rows[0].clone());
                                }
                            }
                        }
                    }
                    else {
                        // Handle query results
                        if let Tab::Database(tab_index) = self.current_tab {
                            if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                                db_tab.column_names = cols;
                                db_tab.query_results = rows;
                                db_tab.is_query_running = false;
                            }
                        } else {
                            // Handle legacy results
                            self.column_names = cols;
                            self.query_results = rows;
                            self.is_query_running = false;
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    // Handle database tab errors
                    if let Tab::Database(tab_index) = self.current_tab {
                        if let Some(db_tab) = self.database_tabs.get_mut(tab_index) {
                            db_tab.is_query_running = false;
                        }
                    } else {
                        self.is_query_running = false;
                    }
                }
            }
        }

        // Views
        sidebar_new::show(self, ctx);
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