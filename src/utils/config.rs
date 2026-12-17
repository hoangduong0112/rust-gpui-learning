use std::env;

pub struct AppConfig {
    pub nasa_api_key: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        Self {
            nasa_api_key: env::var("NASA_API_KEY").expect("Missing NASA_API_KEY"),
        }
    }
}
