use lazy_static::lazy_static;
use serde_json;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub app_name: String,
    pub achievement_list: Vec<String>,
    pub game_id: u32,
    pub messages: Messages,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Messages {
    pub achievement: AchievementMessages,
    pub steam_init: SteamInitMessages,
    pub invalid_exe_path: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AchievementMessages {
    pub unlock: String,
    pub not_unlock: String,
    pub not_found: String,
    pub not_check: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SteamInitMessages {
    pub success: String,
    pub error: String,
}

impl Config {
    fn new() -> Config {
        let config_str = include_str!("../../config.json");
        serde_json::from_str(config_str).expect("Load config: FAILED")
    }
}

lazy_static! {
    pub static ref CONFIG: Config = Config::new();
}
