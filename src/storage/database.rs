use crate::models::{KnownDevice, KnownDevicesDatabase, MacAddress};
use anyhow::Result;
use std::path::PathBuf;

pub struct DeviceDatabase {
    path: PathBuf,
    data: KnownDevicesDatabase,
}

impl DeviceDatabase {
    pub fn load(path: PathBuf) -> Result<Self> {
        let data = if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            serde_json::from_str(&content)?
        } else {
            KnownDevicesDatabase::new()
        };

        Ok(Self { path, data })
    }

    pub fn save(&self) -> Result<()> {
        // Criar diretório pai se não existir
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(&self.data)?;
        std::fs::write(&self.path, json)?;
        Ok(())
    }

    pub fn is_known(&self, mac: &MacAddress) -> bool {
        self.data.is_known(mac)
    }

    pub fn add_device(&mut self, device: KnownDevice) -> Result<()> {
        self.data.add_device(device);
        self.save()?;
        Ok(())
    }

    pub fn remove_device(&mut self, mac: &MacAddress) -> Result<bool> {
        let removed = self.data.remove_device(mac);
        if removed {
            self.save()?;
        }
        Ok(removed)
    }

    pub fn list_devices(&self) -> &[KnownDevice] {
        &self.data.devices
    }
}
