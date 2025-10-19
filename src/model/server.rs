#[derive(Clone)]
pub struct Server {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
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