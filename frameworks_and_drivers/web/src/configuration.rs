use std::env;

#[derive(Clone, Debug)]
pub struct Configuration {
    pub address: String,
    pub database_url: Option<String>,
}

impl Configuration {
    pub fn from_environment() -> Self {
        let address = env::var("WEB_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
        let database_url = env::var("DATABASE_URL").ok();

        Self {
            address,
            database_url,
        }
    }
}
