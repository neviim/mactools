pub mod arp;
pub mod network;

use crate::models::Device;
use anyhow::Result;

pub trait Scanner {
    /// Escaneia a rede e retorna lista de dispositivos encontrados
    fn scan(&self) -> Result<Vec<Device>>;
}
