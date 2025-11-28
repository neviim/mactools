## Funcionalidades Planejadas

- Escanear rede local para descobrir dispositivos
- Identificar MAC addresses ativos e inativos
- Manter lista de dispositivos conhecidos/autorizados
- Alertar sobre dispositivos não registrados
- Monitoramento contínuo (modo daemon)
- Múltiplos métodos de notificação

## Requisitos

- Rust 1.70 ou superior
- Privilégios de root/sudo para scan ativo (ou usar `setcap`)
- Linux, macOS ou Windows

## Instalação (Futura)

```bash
# Clonar repositório
git clone <repo-url>
cd mactools

# Compilar
cargo build --release

# Instalar
cargo install --path .
```

## Uso Básico (Planejado)

```bash
# Escanear rede
macmonitor scan

# Adicionar dispositivo conhecido
macmonitor add AA:BB:CC:DD:EE:FF --description "Meu Laptop"

# Iniciar monitoramento
macmonitor monitor --interval 60

# Listar dispositivos
macmonitor list --active
```

## Permissões Linux

Para executar sem sudo:

```bash
sudo setcap cap_net_raw,cap_net_admin=eip ./target/release/macmonitor
```

## Configuração

A ferramenta usa arquivos de configuração em:
- `./config/config.toml` - Configurações gerais
- `./config/known_devices.json` - Dispositivos autorizados

## Desenvolvimento

Veja [PLANEJAMENTO.md](./PLANEJAMENTO.md) para arquitetura completa e roadmap.

## Licença

MIT
