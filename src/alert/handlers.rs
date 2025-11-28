use super::{Alert, Notifier};
use anyhow::Result;
use colored::*;

pub struct ConsoleNotifier {
    use_color: bool,
    show_timestamp: bool,
}

impl ConsoleNotifier {
    pub fn new(use_color: bool, show_timestamp: bool) -> Self {
        Self {
            use_color,
            show_timestamp,
        }
    }
}

impl Notifier for ConsoleNotifier {
    fn send(&self, alert: &Alert) -> Result<()> {
        let timestamp = if self.show_timestamp {
            format!("[{}] ", alert.timestamp.format("%Y-%m-%d %H:%M:%S"))
        } else {
            String::new()
        };

        let message = if self.use_color {
            format!(
                "{}🚨 {} - MAC: {} {}",
                timestamp,
                "ALERTA".red().bold(),
                alert.device.mac_address.to_string().yellow(),
                if let Some(ip) = alert.device.ip_address {
                    format!("| IP: {}", ip.to_string().cyan())
                } else {
                    String::new()
                }
            )
        } else {
            format!(
                "{}[ALERT] {} - MAC: {} {}",
                timestamp,
                alert.message,
                alert.device.mac_address,
                if let Some(ip) = alert.device.ip_address {
                    format!("| IP: {}", ip)
                } else {
                    String::new()
                }
            )
        };

        println!("{}", message);
        Ok(())
    }
}

pub struct LogFileNotifier {
    path: std::path::PathBuf,
}

impl LogFileNotifier {
    pub fn new(path: std::path::PathBuf) -> Self {
        Self { path }
    }
}

impl Notifier for LogFileNotifier {
    fn send(&self, alert: &Alert) -> Result<()> {
        use std::io::Write;

        // Criar diretório se não existir
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;

        writeln!(
            file,
            "[{}] {:?} - MAC: {} - IP: {:?}",
            alert.timestamp.format("%Y-%m-%d %H:%M:%S"),
            alert.alert_type,
            alert.device.mac_address,
            alert.device.ip_address
        )?;

        Ok(())
    }
}
