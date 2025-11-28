use crate::models::Device;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub enum AlertType {
    NewDeviceDetected,
    UnknownDeviceActive,
    DeviceReappeared,
    DeviceDisappeared,
}

#[derive(Debug, Clone)]
pub struct Alert {
    pub alert_type: AlertType,
    pub device: Device,
    pub timestamp: DateTime<Utc>,
    pub message: String,
}

impl Alert {
    pub fn new(alert_type: AlertType, device: Device) -> Self {
        let message = match alert_type {
            AlertType::NewDeviceDetected => {
                format!("Novo dispositivo detectado: {}", device.mac_address)
            }
            AlertType::UnknownDeviceActive => {
                format!("Dispositivo desconhecido ativo: {}", device.mac_address)
            }
            AlertType::DeviceReappeared => {
                format!("Dispositivo reapareceu: {}", device.mac_address)
            }
            AlertType::DeviceDisappeared => {
                format!("Dispositivo desapareceu: {}", device.mac_address)
            }
        };

        Self {
            alert_type,
            device,
            timestamp: Utc::now(),
            message,
        }
    }
}

pub trait Notifier {
    fn send(&self, alert: &Alert) -> anyhow::Result<()>;
}
