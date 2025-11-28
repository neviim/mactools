use crate::alert::handlers::{ConsoleNotifier, LogFileNotifier};
use crate::alert::notifier::{Alert, AlertType, Notifier};
use crate::models::{Device, MacAddress};
use crate::scanner::arp::ArpScanner;
use crate::scanner::network::NetworkInfo;
use crate::storage::config::Config;
use crate::storage::database::DeviceDatabase;
use anyhow::Result;
use colored::*;
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use tokio::time;

pub struct MonitorDaemon {
    interval: Duration,
    interface: String,
    config: Config,
    known_devices: DeviceDatabase,
    last_seen_devices: HashMap<MacAddress, Device>,
    notifiers: Vec<Box<dyn Notifier + Send + Sync>>,
}

impl MonitorDaemon {
    pub fn new(interval: Duration, interface: Option<String>) -> Result<Self> {
        // Detectar interface se não especificada
        let interface = if let Some(iface) = interface {
            iface
        } else {
            NetworkInfo::detect_primary_interface()?
        };

        // Carregar configuração
        let config = Config::default();

        // Carregar dispositivos conhecidos
        let known_devices = DeviceDatabase::load(config.storage.known_devices_file.clone())
            .unwrap_or_else(|_| {
                tracing::warn!("Não foi possível carregar dispositivos conhecidos. Criando novo.");
                DeviceDatabase::load(config.storage.known_devices_file.clone())
                    .expect("Erro ao criar database")
            });

        // Configurar notificadores
        let mut notifiers: Vec<Box<dyn Notifier + Send + Sync>> = Vec::new();

        // Console notifier
        if config.alerts.console.enabled {
            notifiers.push(Box::new(ConsoleNotifier::new(
                config.alerts.console.color,
                config.alerts.console.show_timestamp,
            )));
        }

        // Log file notifier
        if config.alerts.log.enabled {
            notifiers.push(Box::new(LogFileNotifier::new(
                config.alerts.log.file.clone(),
            )));
        }

        Ok(Self {
            interval,
            interface,
            config,
            known_devices,
            last_seen_devices: HashMap::new(),
            notifiers,
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        println!(
            "{} Modo monitor iniciado (intervalo: {}s)",
            "👁️".green().bold(),
            self.interval.as_secs()
        );
        println!("{} Interface: {}", "📡".cyan(), self.interface.yellow());
        println!("{} Pressione Ctrl+C para parar\n", "ℹ️".blue());

        let mut interval_timer = time::interval(self.interval);

        // Primeiro tick é imediato
        interval_timer.tick().await;

        loop {
            if let Err(e) = self.execute_scan().await {
                tracing::error!("Erro durante scan: {}", e);
                eprintln!("{} Erro durante scan: {}", "❌".red(), e);
            }

            interval_timer.tick().await;
        }
    }

    async fn execute_scan(&mut self) -> Result<()> {
        let timestamp = chrono::Local::now();
        tracing::info!("Executando scan...");

        // Executar scan
        let scanner = ArpScanner::new(self.interface.clone());
        let devices = scanner.scan()?;

        tracing::info!("Encontrados {} dispositivos", devices.len());

        // Processar dispositivos encontrados
        let current_devices: HashSet<MacAddress> =
            devices.iter().map(|d| d.mac_address).collect();

        // Verificar novos dispositivos
        for device in &devices {
            let is_known = self.known_devices.is_known(&device.mac_address);
            let is_new = !self.last_seen_devices.contains_key(&device.mac_address);

            if !is_known {
                if is_new {
                    // Dispositivo desconhecido apareceu
                    self.send_alert(Alert::new(
                        AlertType::NewDeviceDetected,
                        device.clone(),
                    ))?;
                } else if self.config.monitoring.unknown_only {
                    // Já foi alertado antes, não alertar novamente
                    continue;
                } else {
                    // Dispositivo desconhecido continua ativo
                    self.send_alert(Alert::new(
                        AlertType::UnknownDeviceActive,
                        device.clone(),
                    ))?;
                }
            } else if is_new && self.config.monitoring.alert_on_online {
                // Dispositivo conhecido voltou à rede
                self.send_alert(Alert::new(AlertType::DeviceReappeared, device.clone()))?;
            }
        }

        // Verificar dispositivos que desapareceram
        if self.config.monitoring.detect_offline {
            for (mac, old_device) in &self.last_seen_devices {
                if !current_devices.contains(mac) {
                    let is_known = self.known_devices.is_known(mac);

                    if is_known && self.config.monitoring.alert_on_offline {
                        self.send_alert(Alert::new(
                            AlertType::DeviceDisappeared,
                            old_device.clone(),
                        ))?;
                    }
                }
            }
        }

        // Atualizar estado
        self.last_seen_devices.clear();
        for device in devices {
            self.last_seen_devices
                .insert(device.mac_address, device);
        }

        println!(
            "{} [{}] Scan completo: {} dispositivos ativos",
            "✓".green(),
            timestamp.format("%H:%M:%S"),
            self.last_seen_devices.len()
        );

        Ok(())
    }

    fn send_alert(&self, alert: Alert) -> Result<()> {
        for notifier in &self.notifiers {
            notifier.send(&alert)?;
        }
        Ok(())
    }

    pub fn reload_known_devices(&mut self) -> Result<()> {
        self.known_devices =
            DeviceDatabase::load(self.config.storage.known_devices_file.clone())?;
        tracing::info!("Dispositivos conhecidos recarregados");
        Ok(())
    }
}
