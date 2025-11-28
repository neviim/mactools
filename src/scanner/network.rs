use anyhow::{anyhow, Result};
use ipnetwork::IpNetwork;
use pnet::datalink;
use std::net::{IpAddr, Ipv4Addr};

pub struct NetworkInfo {
    pub interface_name: String,
    pub ip_address: IpAddr,
    pub netmask: IpAddr,
    pub network: IpAddr,
    pub cidr: u8,
}

impl NetworkInfo {
    /// Detecta automaticamente a interface de rede principal
    pub fn detect_primary_interface() -> Result<String> {
        let interfaces = datalink::interfaces();

        // Filtrar interfaces válidas
        let valid_interface = interfaces
            .into_iter()
            .filter(|iface| {
                // Ignorar loopback
                if iface.is_loopback() {
                    return false;
                }

                // Deve estar up
                if !iface.is_up() {
                    return false;
                }

                // Deve ter pelo menos um IP válido IPv4
                let has_ipv4 = iface.ips.iter().any(|ip| ip.is_ipv4());
                if !has_ipv4 {
                    return false;
                }

                // Filtrar interfaces virtuais comuns
                let name = iface.name.to_lowercase();
                if name.starts_with("docker")
                    || name.starts_with("veth")
                    || name.starts_with("br-")
                    || name.starts_with("virbr")
                    || name.starts_with("vmnet")
                {
                    return false;
                }

                true
            })
            .next();

        match valid_interface {
            Some(iface) => Ok(iface.name),
            None => Err(anyhow!("Nenhuma interface de rede válida encontrada")),
        }
    }

    /// Obtém informações sobre uma interface específica
    pub fn get_interface_info(interface_name: &str) -> Result<NetworkInfo> {
        let interfaces = datalink::interfaces();

        let interface = interfaces
            .iter()
            .find(|iface| iface.name == interface_name)
            .ok_or_else(|| anyhow!("Interface '{}' não encontrada", interface_name))?;

        // Pegar o primeiro IP IPv4
        let ip_network = interface
            .ips
            .iter()
            .find(|ip| ip.is_ipv4())
            .ok_or_else(|| anyhow!("Nenhum endereço IPv4 encontrado na interface"))?;

        let ip_address = ip_network.ip();
        let prefix_len = ip_network.prefix();

        // Calcular netmask a partir do prefix length
        let netmask = if let IpAddr::V4(_) = ip_address {
            let mask = u32::MAX << (32 - prefix_len);
            IpAddr::V4(Ipv4Addr::from(mask))
        } else {
            return Err(anyhow!("Apenas IPv4 é suportado no momento"));
        };

        // Calcular endereço de rede
        let network = if let (IpAddr::V4(ip), IpAddr::V4(mask)) = (ip_address, netmask) {
            let ip_u32 = u32::from(ip);
            let mask_u32 = u32::from(mask);
            let network_u32 = ip_u32 & mask_u32;
            IpAddr::V4(Ipv4Addr::from(network_u32))
        } else {
            return Err(anyhow!("Erro ao calcular endereço de rede"));
        };

        Ok(NetworkInfo {
            interface_name: interface_name.to_string(),
            ip_address,
            netmask,
            network,
            cidr: prefix_len,
        })
    }

    /// Calcula todos os IPs da subnet
    pub fn get_subnet_hosts(&self) -> Vec<IpAddr> {
        let mut hosts = Vec::new();

        if let IpAddr::V4(network_addr) = self.network {
            // Usar ipnetwork para calcular range
            let network_str = format!("{}/{}", network_addr, self.cidr);
            if let Ok(ip_network) = network_str.parse::<IpNetwork>() {
                // Iterar por todos os IPs da rede (exceto network e broadcast)
                for ip in ip_network.iter() {
                    if let IpAddr::V4(ipv4) = ip {
                        // Pular endereço de rede e broadcast
                        if ipv4 != network_addr && !is_broadcast(ipv4, self.cidr) {
                            hosts.push(IpAddr::V4(ipv4));
                        }
                    }
                }
            }
        }

        hosts
    }
}

/// Verifica se um IP é broadcast para uma determinada subnet
fn is_broadcast(ip: Ipv4Addr, cidr: u8) -> bool {
    if cidr >= 32 {
        return false;
    }

    let ip_u32 = u32::from(ip);
    let mask = u32::MAX << (32 - cidr);
    let broadcast = (!mask) | (ip_u32 & mask);

    ip_u32 == broadcast
}
