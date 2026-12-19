use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct CanvasApp {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub icon: String,
    pub x: i32,
    pub y: i32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PanelConfig {
    pub enabled: bool,
    pub hover_zone_px: i32,
    pub height: i32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub canvas: Vec<CanvasApp>,
    pub panel: PanelConfig,
}

impl Default for PanelConfig {
    fn default() -> Self {
        Self { enabled: true, hover_zone_px: 40, height: 140 }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self { canvas: vec![], panel: PanelConfig::default() }
    }
}

pub fn config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config/hypr-canvas-launcher/apps.json")
}

pub fn load_config() -> Config {
    let path = config_path();
    let data = match fs::read_to_string(&path) {
        Ok(d) => d,
        Err(_) => return Config::default(),
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn save_config(cfg: &Config) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(data) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, data);
    }
}
