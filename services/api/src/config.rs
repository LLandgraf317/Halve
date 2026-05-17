use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub supabase_jwt_secret: String,
    pub supabase_url: String,
    pub allowed_origins: Vec<String>,
    pub fx_api_url: String,
    pub bind_addr: String,
    pub stripe_webhook_secret: Option<String>,
    pub revenuecat_webhook_secret: Option<String>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let _ = dotenvy::dotenv();
        Ok(Self {
            database_url: env::var("DATABASE_URL")?,
            supabase_jwt_secret: env::var("SUPABASE_JWT_SECRET")?,
            supabase_url: env::var("SUPABASE_URL")?,
            allowed_origins: env::var("ALLOWED_ORIGINS")
                .unwrap_or_else(|_| "http://localhost:3000".into())
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            fx_api_url: env::var("FX_API_URL")
                .unwrap_or_else(|_| "https://api.exchangerate.host/latest".into()),
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into()),
            stripe_webhook_secret: env::var("STRIPE_WEBHOOK_SECRET").ok(),
            revenuecat_webhook_secret: env::var("REVENUECAT_WEBHOOK_SECRET").ok(),
        })
    }
}
