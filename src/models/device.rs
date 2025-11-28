use super::MacAddress;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub mac_address: MacAddress,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<IpAddr>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,

    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,

    pub is_active: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_type: Option<DeviceType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceType {
    Laptop,
    Desktop,
    Mobile,
    Tablet,
    Network,    // Router, Switch, etc.
    Printer,
    Iot,        // Smart devices
    Server,
    Unknown,
}

impl Device {
    pub fn new(mac_address: MacAddress) -> Self {
        let now = Utc::now();
        Self {
            mac_address,
            ip_address: None,
            hostname: None,
            vendor: None,
            first_seen: now,
            last_seen: now,
            is_active: true,
            description: None,
            owner: None,
            device_type: None,
        }
    }

    pub fn update_last_seen(&mut self) {
        self.last_seen = Utc::now();
        self.is_active = true;
    }

    pub fn mark_inactive(&mut self) {
        self.is_active = false;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnownDevice {
    pub mac_address: MacAddress,
    pub description: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_type: Option<String>,

    pub registered_at: DateTime<Utc>,
    pub trusted: bool,

    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KnownDevicesDatabase {
    pub version: String,
    pub last_updated: DateTime<Utc>,
    pub devices: Vec<KnownDevice>,
}

impl KnownDevicesDatabase {
    pub fn new() -> Self {
        Self {
            version: "1.0".to_string(),
            last_updated: Utc::now(),
            devices: Vec::new(),
        }
    }

    pub fn is_known(&self, mac: &MacAddress) -> bool {
        self.devices.iter().any(|d| &d.mac_address == mac)
    }

    pub fn add_device(&mut self, device: KnownDevice) {
        self.devices.push(device);
        self.last_updated = Utc::now();
    }

    pub fn remove_device(&mut self, mac: &MacAddress) -> bool {
        let len_before = self.devices.len();
        self.devices.retain(|d| &d.mac_address != mac);
        let removed = self.devices.len() != len_before;
        if removed {
            self.last_updated = Utc::now();
        }
        removed
    }
}

impl Default for KnownDevicesDatabase {
    fn default() -> Self {
        Self::new()
    }
}
