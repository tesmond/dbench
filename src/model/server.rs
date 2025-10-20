#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Server {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
}

impl Server {
    pub fn load_servers() -> Vec<Self> {
        if let Some(config_dir) = dirs::config_dir() {
            let config_path = config_dir.join("dbench").join("servers.json");
            if let Ok(content) = std::fs::read_to_string(&config_path) {
                if let Ok(servers) = serde_json::from_str(&content) {
                    return servers;
                }
            }
        }
        Vec::new()
    }

    pub fn save_servers(servers: &[Self]) {
        if let Some(config_dir) = dirs::config_dir() {
            let config_path = config_dir.join("dbench").join("servers.json");
            if let Ok(_) = std::fs::create_dir_all(config_path.parent().unwrap()) {
                if let Ok(json) = serde_json::to_string_pretty(servers) {
                    let _ = std::fs::write(&config_path, json);
                }
            }
        }
    }
}

impl Default for Server {
    fn default() -> Self {
        Self {
            name: String::new(),
            host: "localhost".to_string(),
            port: 5432,
            user: "postgres".to_string(),
        }
    }
}

#[derive(Clone)]
pub struct TableColumn {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
}

impl Default for TableColumn {
    fn default() -> Self {
        Self {
            name: "new_column".to_string(),
            data_type: "TEXT".to_string(),
            nullable: true,
        }
    }
}