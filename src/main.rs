use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::*;
use std::time::Duration;

mod models;
mod scanner;
mod storage;
mod alert;
mod monitor;

#[derive(Parser)]
#[command(name = "macmonitor")]
#[command(about = "Ferramenta de monitoramento de MAC addresses na rede local", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Escanear a rede uma vez
    Scan {
        /// Mostrar apenas dispositivos novos/desconhecidos
        #[arg(short, long)]
        new_only: bool,

        /// Interface de rede (auto-detecta se não especificado)
        #[arg(short, long)]
        interface: Option<String>,
    },

    /// Adicionar dispositivo à lista de conhecidos
    Add {
        /// Endereço MAC (formato: AA:BB:CC:DD:EE:FF)
        mac_address: String,

        /// Descrição do dispositivo
        #[arg(short, long)]
        description: Option<String>,

        /// Proprietário do dispositivo
        #[arg(short, long)]
        owner: Option<String>,
    },

    /// Remover dispositivo da lista de conhecidos
    Remove {
        /// Endereço MAC a ser removido
        mac_address: String,
    },

    /// Listar dispositivos
    List {
        /// Mostrar apenas dispositivos conhecidos
        #[arg(short, long)]
        known: bool,

        /// Mostrar apenas dispositivos ativos
        #[arg(short, long)]
        active: bool,
    },

    /// Iniciar monitoramento contínuo
    Monitor {
        /// Intervalo entre scans em segundos
        #[arg(short, long, default_value = "60")]
        interval: u64,

        /// Interface de rede
        #[arg(short = 'i', long)]
        interface: Option<String>,
    },

    /// Mostrar histórico de dispositivos
    History {
        /// Últimas N horas
        #[arg(short, long)]
        last: Option<String>,
    },

    /// Exportar dados
    Export {
        /// Formato de saída (json, csv)
        #[arg(short, long, default_value = "json")]
        format: String,

        /// Arquivo de saída
        #[arg(short, long)]
        output: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // Inicializar logging
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Scan { new_only, interface } => {
            use scanner::network::NetworkInfo;
            use scanner::arp::ArpScanner;
            use storage::database::DeviceDatabase;
            use storage::config::Config;

            println!("{}", "🔍 Escaneando rede...".cyan().bold());

            // 1. Detectar ou usar interface especificada
            let interface_name = if let Some(iface) = interface {
                iface
            } else {
                match NetworkInfo::detect_primary_interface() {
                    Ok(iface) => {
                        println!("{} {}", "Interface detectada:".green(), iface.yellow());
                        iface
                    }
                    Err(e) => {
                        eprintln!("{} {}", "Erro ao detectar interface:".red(), e);
                        return Err(e);
                    }
                }
            };

            // 2. Obter informações da interface
            match NetworkInfo::get_interface_info(&interface_name) {
                Ok(info) => {
                    println!("{} {}", "IP:".green(), info.ip_address.to_string().yellow());
                    println!("{} {}/{}", "Rede:".green(), info.network.to_string().yellow(), info.cidr);
                }
                Err(e) => {
                    eprintln!("{} {}", "Aviso:".yellow(), e);
                }
            }

            // 3. Executar scan
            let scanner = ArpScanner::new(interface_name);
            let devices = match scanner.scan() {
                Ok(devs) => devs,
                Err(e) => {
                    eprintln!("{} {}", "Erro ao escanear:".red(), e);
                    return Err(e);
                }
            };

            println!("\n{} {} dispositivos encontrados", "✓".green().bold(), devices.len());

            // 4. Carregar dispositivos conhecidos
            let config = Config::default();
            let known_db = match DeviceDatabase::load(config.storage.known_devices_file) {
                Ok(db) => Some(db),
                Err(_) => {
                    if new_only {
                        println!("{}", "Aviso: Arquivo de dispositivos conhecidos não encontrado. Mostrando todos.".yellow());
                    }
                    None
                }
            };

            // 5. Filtrar e exibir
            println!("\n{}", "Dispositivos:".cyan().bold());
            println!("{}", "─".repeat(80));

            let mut count = 0;
            for device in devices {
                let is_known = known_db.as_ref().map(|db| db.is_known(&device.mac_address)).unwrap_or(false);

                if new_only && is_known {
                    continue;
                }

                count += 1;

                let status = if is_known {
                    "✓ Conhecido".green()
                } else {
                    "⚠ Desconhecido".yellow().bold()
                };

                println!(
                    "{:2}. {} {} | {} {}",
                    count,
                    "MAC:".cyan(),
                    device.mac_address.to_string().white().bold(),
                    "IP:".cyan(),
                    device.ip_address.map(|ip| ip.to_string()).unwrap_or_else(|| "N/A".to_string()).white()
                );
                println!("    {}", status);

                // Mostrar fabricante se disponível
                if let Some(vendor) = device.mac_address.vendor() {
                    println!("    {} {}", "Fabricante:".cyan(), vendor.white());
                }
                println!();
            }

            if count == 0 && new_only {
                println!("{}", "Nenhum dispositivo desconhecido encontrado.".green());
            }

            println!("{}", "─".repeat(80));
        }

        Commands::Add { mac_address, description, owner } => {
            use storage::database::DeviceDatabase;
            use storage::config::Config;
            use models::{KnownDevice, MacAddress};
            use std::str::FromStr;

            println!("{}", format!("➕ Adicionando dispositivo: {}", mac_address).green());

            // Parsear MAC address
            let mac = match MacAddress::from_str(&mac_address) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("{} {}", "Erro ao parsear MAC address:".red(), e);
                    return Err(e);
                }
            };

            // Carregar database
            let config = Config::default();
            let mut db = DeviceDatabase::load(config.storage.known_devices_file.clone())?;

            // Verificar se já existe
            if db.is_known(&mac) {
                println!("{}", "⚠ Este dispositivo já está registrado!".yellow());
                return Ok(());
            }

            // Criar novo dispositivo conhecido
            let known_device = KnownDevice {
                mac_address: mac,
                description: description.unwrap_or_else(|| "Sem descrição".to_string()),
                owner,
                device_type: None,
                registered_at: chrono::Utc::now(),
                trusted: true,
                notes: String::new(),
            };

            // Adicionar e salvar
            db.add_device(known_device)?;

            println!("{} Dispositivo adicionado com sucesso!", "✓".green().bold());
        }

        Commands::Remove { mac_address } => {
            use storage::database::DeviceDatabase;
            use storage::config::Config;
            use models::MacAddress;
            use std::str::FromStr;

            println!("{}", format!("➖ Removendo dispositivo: {}", mac_address).yellow());

            // Parsear MAC address
            let mac = match MacAddress::from_str(&mac_address) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("{} {}", "Erro ao parsear MAC address:".red(), e);
                    return Err(e);
                }
            };

            // Carregar database
            let config = Config::default();
            let mut db = DeviceDatabase::load(config.storage.known_devices_file.clone())?;

            // Remover
            if db.remove_device(&mac)? {
                println!("{} Dispositivo removido com sucesso!", "✓".green().bold());
            } else {
                println!("{}", "⚠ Dispositivo não encontrado na lista de conhecidos.".yellow());
            }
        }

        Commands::List { known, active } => {
            use storage::database::DeviceDatabase;
            use storage::config::Config;
            use scanner::arp::ArpScanner;

            println!("{}", "📋 Listando dispositivos...".cyan());

            if known || !active {
                // Listar dispositivos conhecidos
                let config = Config::default();
                let db = DeviceDatabase::load(config.storage.known_devices_file)?;
                let devices = db.list_devices();

                if devices.is_empty() {
                    println!("{}", "Nenhum dispositivo conhecido cadastrado.".yellow());
                } else {
                    println!("\n{} dispositivos conhecidos:", devices.len());
                    println!("{}", "─".repeat(80));

                    for (idx, device) in devices.iter().enumerate() {
                        println!(
                            "{:2}. {} {}",
                            idx + 1,
                            "MAC:".cyan(),
                            device.mac_address.to_string().white().bold()
                        );
                        println!("    {} {}", "Descrição:".cyan(), device.description.green());
                        if let Some(owner) = &device.owner {
                            println!("    {} {}", "Proprietário:".cyan(), owner.yellow());
                        }
                        println!("    {} {}", "Registrado em:".cyan(),
                                 device.registered_at.format("%Y-%m-%d %H:%M:%S").to_string().white());
                        println!();
                    }
                    println!("{}", "─".repeat(80));
                }
            }

            if active {
                // Listar dispositivos ativos (scan)
                println!("\n{}", "Escaneando dispositivos ativos...".cyan());
                let scanner = ArpScanner::new(String::new());
                let devices = scanner.scan()?;

                if devices.is_empty() {
                    println!("{}", "Nenhum dispositivo ativo encontrado.".yellow());
                } else {
                    println!("\n{} dispositivos ativos:", devices.len());
                    println!("{}", "─".repeat(80));

                    for (idx, device) in devices.iter().enumerate() {
                        println!(
                            "{:2}. {} {} | {} {}",
                            idx + 1,
                            "MAC:".cyan(),
                            device.mac_address.to_string().white().bold(),
                            "IP:".cyan(),
                            device.ip_address.map(|ip| ip.to_string()).unwrap_or_else(|| "N/A".to_string()).white()
                        );
                    }
                    println!("{}", "─".repeat(80));
                }
            }
        }

        Commands::Monitor { interval, interface } => {
            use monitor::MonitorDaemon;

            let mut daemon = MonitorDaemon::new(Duration::from_secs(interval), interface)?;
            daemon.run().await?;
        }

        Commands::History { last } => {
            println!("{}", "📜 Histórico de dispositivos...".cyan());
            // TODO: Implementar history
            todo!("Implementar comando history");
        }

        Commands::Export { format, output } => {
            println!("{}", format!("💾 Exportando para {} em formato {}...", output, format).green());
            // TODO: Implementar export
            todo!("Implementar comando export");
        }
    }

    Ok(())
}
