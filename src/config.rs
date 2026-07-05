use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub token: String,
    pub client_id: String,
    pub bot_name: String,
    pub prefix: String,
    pub owner_ids: Vec<String>,
    pub db_dialect: String,
    pub db_storage: String,
    pub db_host: String,
    pub db_port: String,
    pub db_username: String,
    pub db_password: String,
    pub db_database: String,
    pub db_url: String,
    pub error_webhook: String,
    pub slash_command_webhook: String,
    pub prefix_command_webhook: String,
    pub join_guild_webhook: String,
    pub leave_guild_webhook: String,
    pub ready_webhook: String,
}

impl Config {
    pub fn load() -> Self {
        Self {
            token: get_env("TOKEN", "#"),
            client_id: get_env("CLIENT_ID", "#"),
            bot_name: get_env("BOT_NAME", "Discord Handler"),
            prefix: get_env("PREFIX", "$"),
            owner_ids: get_env("OWNER_IDS", "#,#")
                .split(',')
                .map(|s| s.trim().to_string())
                .collect(),
            db_dialect: get_env("DB_DIALECT", "sqlite"),
            db_storage: get_env("DB_STORAGE", "discord_bot.db"),
            db_host: get_env("DB_HOST", "localhost"),
            db_port: get_env("DB_PORT", "5432"),
            db_username: get_env("DB_USERNAME", "postgres"),
            db_password: get_env("DB_PASSWORD", "postgres"),
            db_database: get_env("DB_DATABASE", "discord_bot"),
            db_url: get_env("DB_URL", "discord_bot.db"),
            error_webhook: get_env("ERROR_WEBHOOK", "#"),
            slash_command_webhook: get_env("SLASH_WEBHOOK", "#"),
            prefix_command_webhook: get_env("PREFIX_WEBHOOK", "#"),
            join_guild_webhook: get_env("JOIN_WEBHOOK", "#"),
            leave_guild_webhook: get_env("LEAVE_WEBHOOK", "#"),
            ready_webhook: get_env("READY_WEBHOOK", "#"),
        }
    }
}

fn get_env(key: &str, fallback: &str) -> String {
    env::var(key).unwrap_or_else(|_| fallback.to_string())
}
