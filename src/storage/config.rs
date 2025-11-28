use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub network: NetworkConfig,
    pub alerts: AlertsConfig,
    pub storage: StorageConfig,
    pub monitoring: MonitoringConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub interface: Option<String>,
    pub scan_interval: u64,
    pub scan_timeout: u64,
    pub retry_count: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AlertsConfig {
    pub enabled: bool,
    pub methods: Vec<String>,
    pub console: ConsoleAlertConfig,
    pub log: LogAlertConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConsoleAlertConfig {
    pub enabled: bool,
    pub color: bool,
    pub show_timestamp: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LogAlertConfig {
    pub enabled: bool,
    pub file: PathBuf,
    pub max_size_mb: u64,
    pub max_backups: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StorageConfig {
    pub known_devices_file: PathBuf,
    pub history_file: PathBuf,
    pub history_retention_days: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MonitoringConfig {
    pub detect_offline: bool,
    pub alert_on_offline: bool,
    pub alert_on_online: bool,
    pub unknown_only: bool,
}

impl Config {
    pub fn load(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn default_path() -> PathBuf {
        PathBuf::from("./config/config.toml")
    }

    pub fn scan_interval(&self) -> Duration {
        Duration::from_secs(self.network.scan_interval)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            network: NetworkConfig {
                interface: None,
                scan_interval: 60,
                scan_timeout: 5,
                retry_count: 2,
            },
            alerts: AlertsConfig {
                enabled: true,
                methods: vec!["console".to_string(), "log".to_string()],
                console: ConsoleAlertConfig {
                    enabled: true,
                    color: true,
                    show_timestamp: true,
                },
                log: LogAlertConfig {
                    enabled: true,
                    file: PathBuf::from("./logs/alerts.log"),
                    max_size_mb: 10,
                    max_backups: 5,
                },
            },
            storage: StorageConfig {
                known_devices_file: PathBuf::from("./config/known_devices.json"),
                history_file: PathBuf::from("./data/history.db"),
                history_retention_days: 30,
            },
            monitoring: MonitoringConfig {
                detect_offline: true,
                alert_on_offline: false,
                alert_on_online: false,
                unknown_only: true,
            },
        }
    }
}
