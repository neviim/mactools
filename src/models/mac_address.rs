use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MacAddress {
    #[serde(with = "mac_serde")]
    pub octets: [u8; 6],
}

impl MacAddress {
    pub fn new(octets: [u8; 6]) -> Self {
        Self { octets }
    }

    /// Retorna o fabricante baseado no OUI (3 primeiros octetos)
    pub fn vendor(&self) -> Option<String> {
        // Lookup básico de vendors comuns
        // Em produção, isso deveria usar um database OUI completo
        let oui = (self.octets[0] as u32) << 16
            | (self.octets[1] as u32) << 8
            | (self.octets[2] as u32);

        let vendor = match oui {
            0x000000..=0x00000F => "Xerox",
            0x001124 => "Cisco Systems",
            0x0050C2 => "IEEE 802.11",
            0x08002B => "DEC",
            0x242FD0 => "TP-Link",
            0x3CCD93 => "Liteon",
            0x485D60 => "Huawei",
            0x5855CA => "Apple",
            0x60AB14 => "Samsung Electronics",
            0x687F74 => "Xiaomi",
            0x6C3B6B => "Intel",
            0x78D2E3 => "D-Link",
            0x8C3BAD => "Samsung Electronics",
            0xB06EBF => "LG Electronics",
            0xB01921 => "Espressif Inc.",  // ESP32/ESP8266
            0xDC4A3E => "Raspberry Pi",
            0xE4956E => "Google",
            0xFC8E7E => "Amazon Technologies",
            _ => {
                // Tentativa de identificação genérica por range
                match oui >> 12 {
                    0x78 => "Unknown (likely Asia)",
                    0xB0 => "Unknown (likely Korea)",
                    0xFC | 0xF4 | 0xF8 => "Unknown (IoT device)",
                    _ => "Unknown",
                }
            }
        };

        Some(vendor.to_string())
    }

    /// Verifica se é um endereço broadcast
    pub fn is_broadcast(&self) -> bool {
        self.octets == [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
    }

    /// Verifica se é um endereço multicast
    pub fn is_multicast(&self) -> bool {
        (self.octets[0] & 0x01) != 0
    }

    /// Verifica se é um endereço local (locally administered)
    pub fn is_local(&self) -> bool {
        (self.octets[0] & 0x02) != 0
    }
}

impl FromStr for MacAddress {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let parts: Vec<&str> = s.split(':').collect();

        if parts.len() != 6 {
            return Err(anyhow!("MAC address deve ter 6 octetos separados por ':'"));
        }

        let mut octets = [0u8; 6];
        for (i, part) in parts.iter().enumerate() {
            octets[i] = u8::from_str_radix(part, 16)
                .map_err(|_| anyhow!("Octeto inválido: {}", part))?;
        }

        Ok(MacAddress::new(octets))
    }
}

impl fmt::Display for MacAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            self.octets[0],
            self.octets[1],
            self.octets[2],
            self.octets[3],
            self.octets[4],
            self.octets[5]
        )
    }
}

// Custom serialization for MAC address
mod mac_serde {
    use super::*;
    use serde::{Deserializer, Serializer};

    pub fn serialize<S>(octets: &[u8; 6], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mac = MacAddress::new(*octets);
        serializer.serialize_str(&mac.to_string())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8; 6], D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        let mac = MacAddress::from_str(&s).map_err(serde::de::Error::custom)?;
        Ok(mac.octets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_mac_address() {
        let mac = MacAddress::from_str("AA:BB:CC:DD:EE:FF").unwrap();
        assert_eq!(mac.octets, [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
    }

    #[test]
    fn test_display_mac_address() {
        let mac = MacAddress::new([0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF]);
        assert_eq!(mac.to_string(), "AA:BB:CC:DD:EE:FF");
    }

    #[test]
    fn test_broadcast() {
        let mac = MacAddress::new([0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert!(mac.is_broadcast());
    }
}
