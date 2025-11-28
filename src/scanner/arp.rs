use crate::models::{Device, MacAddress};
use crate::scanner::network::NetworkInfo;
use anyhow::{anyhow, Context, Result};
use pnet::datalink::{self, Channel, NetworkInterface};
use pnet::packet::arp::{ArpHardwareTypes, ArpOperations, ArpPacket, MutableArpPacket};
use pnet::packet::ethernet::{EtherTypes, EthernetPacket, MutableEthernetPacket};
use pnet::packet::{MutablePacket, Packet};
use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr};
use std::process::Command;
use std::str::FromStr;
use std::time::Duration;

pub struct ArpScanner {
    interface: String,
}

impl ArpScanner {
    pub fn new(interface: String) -> Self {
        Self { interface }
    }

    pub fn scan(&self) -> Result<Vec<Device>> {
        // Tentar scan ARP ativo primeiro, se falhar usar tabela do sistema
        match self.active_scan() {
            Ok(devices) if !devices.is_empty() => Ok(devices),
            _ => {
                tracing::warn!("Scan ARP ativo falhou ou não encontrou dispositivos. Usando tabela ARP do sistema.");
                Self::read_system_arp_table()
            }
        }
    }

    /// Scan ARP ativo - envia requests para descobrir dispositivos
    pub fn active_scan(&self) -> Result<Vec<Device>> {
        // Obter informações da interface
        let network_info = NetworkInfo::get_interface_info(&self.interface)?;

        // Obter a interface para envio/recepção de pacotes
        let interface = self.get_network_interface()?;

        // Obter nosso MAC address
        let source_mac = interface
            .mac
            .ok_or_else(|| anyhow!("Interface não possui MAC address"))?;

        if let IpAddr::V4(source_ip) = network_info.ip_address {
            // Obter lista de IPs para escanear
            let target_ips = network_info.get_subnet_hosts();

            tracing::info!(
                "Iniciando scan ARP ativo em {} IPs na subnet {}/{}",
                target_ips.len(),
                network_info.network,
                network_info.cidr
            );

            // Executar scan
            let devices = self.scan_subnet(
                &interface,
                source_mac,
                source_ip,
                &target_ips,
            )?;

            Ok(devices)
        } else {
            Err(anyhow!("Apenas IPv4 é suportado para scan ARP ativo"))
        }
    }

    fn get_network_interface(&self) -> Result<NetworkInterface> {
        let interfaces = datalink::interfaces();
        interfaces
            .into_iter()
            .find(|iface| iface.name == self.interface)
            .ok_or_else(|| anyhow!("Interface '{}' não encontrada", self.interface))
    }

    fn scan_subnet(
        &self,
        interface: &NetworkInterface,
        source_mac: pnet::datalink::MacAddr,
        source_ip: Ipv4Addr,
        target_ips: &[IpAddr],
    ) -> Result<Vec<Device>> {
        // Criar canal de comunicação
        let (mut tx, mut rx) = match datalink::channel(interface, Default::default())? {
            Channel::Ethernet(tx, rx) => (tx, rx),
            _ => return Err(anyhow!("Canal Ethernet não suportado")),
        };

        let mut discovered_devices = HashSet::new();

        // Enviar ARP requests para cada IP
        for target_ip in target_ips.iter().take(254) {
            // Limitar a 254 IPs por scan
            if let IpAddr::V4(ipv4) = target_ip {
                // Pular nosso próprio IP
                if *ipv4 == source_ip {
                    continue;
                }

                // Enviar ARP request
                if let Err(e) = self.send_arp_request(&mut tx, source_mac, source_ip, *ipv4) {
                    tracing::warn!("Erro ao enviar ARP request para {}: {}", ipv4, e);
                }
            }
        }

        // Aguardar respostas por um período
        let timeout = Duration::from_millis(100);
        let start = std::time::Instant::now();

        while start.elapsed() < Duration::from_secs(3) {
            match rx.next() {
                Ok(packet) => {
                    if let Some(device) = self.process_arp_reply(packet) {
                        discovered_devices.insert((device.mac_address, device.ip_address));
                    }
                }
                Err(e) => {
                    // Timeout é esperado
                    if start.elapsed() > timeout {
                        break;
                    }
                    tracing::trace!("Erro ao receber pacote: {}", e);
                }
            }
        }

        // Converter HashSet para Vec<Device>
        let devices = discovered_devices
            .into_iter()
            .map(|(mac, ip)| {
                let mut device = Device::new(mac);
                device.ip_address = ip;
                device
            })
            .collect();

        Ok(devices)
    }

    fn send_arp_request(
        &self,
        tx: &mut Box<dyn datalink::DataLinkSender>,
        source_mac: pnet::datalink::MacAddr,
        source_ip: Ipv4Addr,
        target_ip: Ipv4Addr,
    ) -> Result<()> {
        // Buffer para pacote Ethernet + ARP
        let mut ethernet_buffer = [0u8; 42];
        let mut ethernet_packet = MutableEthernetPacket::new(&mut ethernet_buffer)
            .ok_or_else(|| anyhow!("Erro ao criar pacote Ethernet"))?;

        // Configurar pacote Ethernet
        ethernet_packet.set_destination(pnet::datalink::MacAddr::broadcast());
        ethernet_packet.set_source(source_mac);
        ethernet_packet.set_ethertype(EtherTypes::Arp);

        // Buffer para pacote ARP
        let mut arp_buffer = [0u8; 28];
        let mut arp_packet = MutableArpPacket::new(&mut arp_buffer)
            .ok_or_else(|| anyhow!("Erro ao criar pacote ARP"))?;

        // Configurar pacote ARP
        arp_packet.set_hardware_type(ArpHardwareTypes::Ethernet);
        arp_packet.set_protocol_type(EtherTypes::Ipv4);
        arp_packet.set_hw_addr_len(6);
        arp_packet.set_proto_addr_len(4);
        arp_packet.set_operation(ArpOperations::Request);
        arp_packet.set_sender_hw_addr(source_mac);
        arp_packet.set_sender_proto_addr(source_ip);
        arp_packet.set_target_hw_addr(pnet::datalink::MacAddr::zero());
        arp_packet.set_target_proto_addr(target_ip);

        // Copiar ARP para payload do Ethernet
        ethernet_packet.set_payload(arp_packet.packet());

        // Enviar pacote
        tx.send_to(ethernet_packet.packet(), None)
            .ok_or_else(|| anyhow!("Erro ao enviar pacote"))?
            .context("Falha ao enviar pacote ARP")?;

        Ok(())
    }

    fn process_arp_reply(&self, packet: &[u8]) -> Option<Device> {
        let ethernet = EthernetPacket::new(packet)?;

        // Verificar se é um pacote ARP
        if ethernet.get_ethertype() != EtherTypes::Arp {
            return None;
        }

        let arp = ArpPacket::new(ethernet.payload())?;

        // Verificar se é uma resposta ARP
        if arp.get_operation() != ArpOperations::Reply {
            return None;
        }

        // Extrair MAC e IP do sender
        let mac_addr = arp.get_sender_hw_addr();
        let ip_addr = arp.get_sender_proto_addr();

        // Converter pnet::MacAddr para nosso MacAddress
        let mac = MacAddress::new([
            mac_addr.0, mac_addr.1, mac_addr.2, mac_addr.3, mac_addr.4, mac_addr.5,
        ]);

        let mut device = Device::new(mac);
        device.ip_address = Some(IpAddr::V4(ip_addr));

        Some(device)
    }

    /// Lê a tabela ARP do sistema (funciona sem privilégios root)
    pub fn read_system_arp_table() -> Result<Vec<Device>> {
        #[cfg(target_os = "linux")]
        {
            Self::read_arp_table_linux()
        }

        #[cfg(not(target_os = "linux"))]
        {
            Self::read_arp_table_command()
        }
    }

    #[cfg(target_os = "linux")]
    fn read_arp_table_linux() -> Result<Vec<Device>> {
        use std::fs;

        let content = fs::read_to_string("/proc/net/arp")
            .context("Erro ao ler /proc/net/arp. Verifique as permissões.")?;

        let mut devices = Vec::new();

        // Pular a primeira linha (cabeçalho)
        for line in content.lines().skip(1) {
            if let Some(device) = Self::parse_arp_line_linux(line)? {
                devices.push(device);
            }
        }

        Ok(devices)
    }

    #[cfg(target_os = "linux")]
    fn parse_arp_line_linux(line: &str) -> Result<Option<Device>> {
        // Formato do /proc/net/arp:
        // IP address       HW type     Flags       HW address            Mask     Device
        // 192.168.1.1      0x1         0x2         aa:bb:cc:dd:ee:ff     *        eth0

        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() < 4 {
            return Ok(None);
        }

        let ip_str = parts[0];
        let hw_address = parts[3];
        let flags = parts[2];

        // Flags 0x2 significa que a entrada é válida (COMPLETE)
        // 0x0 significa incomplete, que devemos ignorar
        if flags == "0x0" || hw_address == "00:00:00:00:00:00" {
            return Ok(None);
        }

        // Parsear IP
        let ip_address = IpAddr::from_str(ip_str)
            .context(format!("Erro ao parsear IP: {}", ip_str))?;

        // Parsear MAC
        let mac_address = MacAddress::from_str(hw_address)
            .context(format!("Erro ao parsear MAC: {}", hw_address))?;

        let mut device = Device::new(mac_address);
        device.ip_address = Some(ip_address);

        Ok(Some(device))
    }

    #[cfg(not(target_os = "linux"))]
    fn read_arp_table_command() -> Result<Vec<Device>> {
        // Usar comando 'arp -a' em outros sistemas
        let output = Command::new("arp")
            .arg("-a")
            .output()
            .context("Erro ao executar comando 'arp -a'")?;

        if !output.status.success() {
            return Err(anyhow!("Comando 'arp -a' falhou"));
        }

        let content = String::from_utf8_lossy(&output.stdout);
        let mut devices = Vec::new();

        for line in content.lines() {
            if let Some(device) = Self::parse_arp_line_generic(line)? {
                devices.push(device);
            }
        }

        Ok(devices)
    }

    #[cfg(not(target_os = "linux"))]
    fn parse_arp_line_generic(line: &str) -> Result<Option<Device>> {
        // Formato comum do 'arp -a':
        // ? (192.168.1.1) at aa:bb:cc:dd:ee:ff [ether] on eth0
        // ou
        // hostname (192.168.1.1) at aa:bb:cc:dd:ee:ff on en0 ifscope [ethernet]

        // Procurar por padrões de IP e MAC
        let ip_pattern = regex::Regex::new(r"\(([0-9.]+)\)")?;
        let mac_pattern = regex::Regex::new(r"([0-9a-fA-F]{1,2}[:-]){5}[0-9a-fA-F]{1,2}")?;

        let ip_str = ip_pattern
            .captures(line)
            .and_then(|cap| cap.get(1))
            .map(|m| m.as_str());

        let mac_str = mac_pattern.find(line).map(|m| m.as_str());

        if let (Some(ip), Some(mac)) = (ip_str, mac_str) {
            let ip_address = IpAddr::from_str(ip)
                .context(format!("Erro ao parsear IP: {}", ip))?;

            // Normalizar formato do MAC (converter - para :)
            let mac_normalized = mac.replace('-', ":");
            let mac_address = MacAddress::from_str(&mac_normalized)
                .context(format!("Erro ao parsear MAC: {}", mac))?;

            let mut device = Device::new(mac_address);
            device.ip_address = Some(ip_address);

            Ok(Some(device))
        } else {
            Ok(None)
        }
    }
}
