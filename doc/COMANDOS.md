# Referência Rápida de Comandos - MAC Monitor

## Instalação/Compilação

```bash
# Compilar
cargo build --release

# Dar permissões para scan ativo (opcional)
sudo setcap cap_net_raw,cap_net_admin=eip ./target/release/macmonitor
```

---

## Comando: scan

### Escanear todos os dispositivos
```bash
./target/release/macmonitor scan
```

### Mostrar apenas desconhecidos (DETECTAR INTRUSOS)
```bash
./target/release/macmonitor scan --new-only
```

### Escanear interface específica
```bash
./target/release/macmonitor scan --interface eth0
./target/release/macmonitor scan --interface wlan0
```

---

## Comando: add

### Adicionar dispositivo completo
```bash
./target/release/macmonitor add "AA:BB:CC:DD:EE:FF" \
  --description "Descrição do dispositivo" \
  --owner "Nome do proprietário"
```

### Adicionar apenas com descrição
```bash
./target/release/macmonitor add "AA:BB:CC:DD:EE:FF" \
  --description "Router TP-Link"
```

### Adicionar mínimo (só MAC)
```bash
./target/release/macmonitor add "AA:BB:CC:DD:EE:FF"
```

### Cadastrar múltiplos dispositivos (script)
```bash
#!/bin/bash
./target/release/macmonitor add "AA:BB:CC:DD:EE:01" --description "Router" --owner "Rede"
./target/release/macmonitor add "AA:BB:CC:DD:EE:02" --description "Switch" --owner "Rede"
./target/release/macmonitor add "11:22:33:44:55:01" --description "Laptop João" --owner "João"
./target/release/macmonitor add "11:22:33:44:55:02" --description "Laptop Maria" --owner "Maria"
./target/release/macmonitor add "FF:EE:DD:CC:BB:01" --description "Impressora" --owner "Escritório"
```

---

## Comando: remove

### Remover dispositivo
```bash
./target/release/macmonitor remove "AA:BB:CC:DD:EE:FF"
```

### Atualizar informações (remover e re-adicionar)
```bash
./target/release/macmonitor remove "AA:BB:CC:DD:EE:FF"
./target/release/macmonitor add "AA:BB:CC:DD:EE:FF" \
  --description "Nova descrição" \
  --owner "Novo proprietário"
```

---

## Comando: list

### Listar dispositivos conhecidos
```bash
./target/release/macmonitor list --known
```

### Listar dispositivos ativos agora
```bash
./target/release/macmonitor list --active
```

### Listar ambos
```bash
./target/release/macmonitor list --known
./target/release/macmonitor list --active
```

---

## Comando: monitor

### Monitor básico (intervalo padrão 60s)
```bash
./target/release/macmonitor monitor
```

### Monitor com intervalo personalizado
```bash
./target/release/macmonitor monitor --interval 10   # 10 segundos
./target/release/macmonitor monitor --interval 30   # 30 segundos
./target/release/macmonitor monitor --interval 300  # 5 minutos
```

### Monitor em interface específica
```bash
./target/release/macmonitor monitor --interval 30 --interface eth0
```

### Monitor em background (daemon)
```bash
# Iniciar
nohup ./target/release/macmonitor monitor --interval 60 > /dev/null 2>&1 &
echo $! > /tmp/macmonitor.pid

# Verificar logs
tail -f logs/alerts.log

# Parar
kill $(cat /tmp/macmonitor.pid)
```

---

## Comando: help

### Ajuda geral
```bash
./target/release/macmonitor --help
```

### Ajuda de comando específico
```bash
./target/release/macmonitor scan --help
./target/release/macmonitor add --help
./target/release/macmonitor remove --help
./target/release/macmonitor list --help
./target/release/macmonitor monitor --help
```

### Versão
```bash
./target/release/macmonitor --version
```

---

## Fluxos Comuns

### Setup Inicial
```bash
# 1. Scan inicial
./target/release/macmonitor scan

# 2. Cadastrar dispositivos legítimos
./target/release/macmonitor add "MAC1" --description "..." --owner "..."
./target/release/macmonitor add "MAC2" --description "..." --owner "..."

# 3. Verificar
./target/release/macmonitor list --known

# 4. Scan novamente
./target/release/macmonitor scan
```

### Verificação Diária de Intrusos
```bash
./target/release/macmonitor scan --new-only
```

### Monitoramento Contínuo
```bash
./target/release/macmonitor monitor --interval 30
```

### Auditoria Completa
```bash
./target/release/macmonitor scan > auditoria_$(date +%Y%m%d).txt
./target/release/macmonitor list --known >> auditoria_$(date +%Y%m%d).txt
./target/release/macmonitor scan --new-only >> auditoria_$(date +%Y%m%d).txt
```

---

## Integração com Sistema

### Systemd Service
Criar `/etc/systemd/system/macmonitor.service`:

```ini
[Unit]
Description=MAC Monitor - Network Device Monitoring
After=network.target

[Service]
Type=simple
User=root
ExecStart=/opt/macmonitor/macmonitor monitor --interval 60
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
```

Comandos:
```bash
sudo systemctl enable macmonitor
sudo systemctl start macmonitor
sudo systemctl status macmonitor
sudo journalctl -u macmonitor -f
sudo systemctl stop macmonitor
```

### Cron Jobs
```bash
# Editar crontab
crontab -e
```

Exemplos:
```cron
# Scan a cada hora (apenas desconhecidos)
0 * * * * /opt/macmonitor/macmonitor scan --new-only >> /var/log/macmonitor_hourly.log 2>&1

# Scan completo diário às 2h
0 2 * * * /opt/macmonitor/macmonitor scan >> /var/log/macmonitor_daily.log 2>&1

# Verificação de intrusos a cada 15 minutos
*/15 * * * * /opt/macmonitor/macmonitor scan --new-only >> /var/log/intrusos.log 2>&1
```

---

## Aliases Úteis

Adicionar ao `~/.bashrc` ou `~/.zshrc`:

```bash
alias mac-scan='./target/release/macmonitor scan'
alias mac-intrusos='./target/release/macmonitor scan --new-only'
alias mac-monitor='./target/release/macmonitor monitor --interval 30'
alias mac-list='./target/release/macmonitor list --known'
alias mac-active='./target/release/macmonitor list --active'
alias mac-add='./target/release/macmonitor add'
alias mac-remove='./target/release/macmonitor remove'
alias mac-logs='tail -f logs/alerts.log'
```

Uso:
```bash
mac-scan
mac-intrusos
mac-monitor
mac-list
mac-logs
```

---

## Scripts Úteis

### Backup de Dispositivos Conhecidos
```bash
#!/bin/bash
# backup_devices.sh
mkdir -p backups
cp config/known_devices.json "backups/known_devices_$(date +%Y%m%d_%H%M%S).json"
echo "Backup criado: backups/known_devices_$(date +%Y%m%d_%H%M%S).json"
```

### Alerta por Email
```bash
#!/bin/bash
# check_intrusos.sh
INTRUSOS=$(./target/release/macmonitor scan --new-only 2>&1)

if echo "$INTRUSOS" | grep -q "Desconhecido"; then
    echo "$INTRUSOS" | mail -s "⚠️ ALERTA: Intrusos na rede!" admin@example.com
fi
```

### Dashboard em Tempo Real
```bash
# Atualiza a cada 10 segundos
watch -n 10 './target/release/macmonitor scan --new-only'
```

### Notificação Desktop (Linux)
```bash
#!/bin/bash
# notify_intrusos.sh
INTRUSOS=$(./target/release/macmonitor scan --new-only 2>&1)

if echo "$INTRUSOS" | grep -q "Desconhecido"; then
    notify-send "⚠️ Intruso Detectado" "$INTRUSOS" -u critical
fi
```

---

## Análise de Logs

### Ver logs
```bash
# Últimas 50 linhas
tail -50 logs/alerts.log

# Acompanhar em tempo real
tail -f logs/alerts.log

# Ver logs com paginação
less logs/alerts.log
```

### Filtrar logs
```bash
# Filtrar por MAC específico
grep "AA:BB:CC:DD:EE:FF" logs/alerts.log

# Filtrar por tipo de alerta
grep "NewDeviceDetected" logs/alerts.log

# Contar alertas
grep -c "NewDeviceDetected" logs/alerts.log

# Alertas de hoje
grep "$(date +%Y-%m-%d)" logs/alerts.log

# Alertas das últimas 24 horas
grep "$(date -d '24 hours ago' +%Y-%m-%d)" logs/alerts.log
```

### Estatísticas
```bash
# Total de alertas
wc -l logs/alerts.log

# Alertas por tipo
echo "NewDeviceDetected: $(grep -c 'NewDeviceDetected' logs/alerts.log)"
echo "DeviceReappeared: $(grep -c 'DeviceReappeared' logs/alerts.log)"
echo "DeviceDisappeared: $(grep -c 'DeviceDisappeared' logs/alerts.log)"

# MACs únicos detectados
grep -o 'MAC: [A-F0-9:]\+' logs/alerts.log | sort -u | wc -l
```

---

## Troubleshooting

### Permissão negada
```bash
# Opção 1: Executar com sudo
sudo ./target/release/macmonitor scan

# Opção 2: Dar capabilities
sudo setcap cap_net_raw,cap_net_admin=eip ./target/release/macmonitor

# Verificar capabilities
getcap ./target/release/macmonitor
```

### Nenhum dispositivo encontrado
```bash
# Verificar interfaces disponíveis
ip addr show

# Tentar interface específica
./target/release/macmonitor scan --interface eth0
./target/release/macmonitor scan --interface wlan0

# Listar ativos
./target/release/macmonitor list --active
```

### Dispositivo não marcado como conhecido
```bash
# Verificar cadastro
./target/release/macmonitor list --known | grep "MAC_ADDRESS"

# Verificar formato (deve ser maiúsculo)
# Correto: AA:BB:CC:DD:EE:FF
# Errado: aa:bb:cc:dd:ee:ff

# Re-cadastrar se necessário
./target/release/macmonitor remove "AA:BB:CC:DD:EE:FF"
./target/release/macmonitor add "AA:BB:CC:DD:EE:FF" --description "..."
```

### Limpar logs antigos
```bash
# Backup antes de limpar
cp logs/alerts.log logs/alerts_backup_$(date +%Y%m%d).log

# Limpar
> logs/alerts.log

# Ou manter apenas últimas 1000 linhas
tail -1000 logs/alerts.log > logs/alerts_temp.log
mv logs/alerts_temp.log logs/alerts.log
```

---

## Arquivos Importantes

```
config/known_devices.json        # Dispositivos cadastrados
config/config.toml               # Configurações (criar se necessário)
logs/alerts.log                  # Log de alertas
target/release/macmonitor        # Binário executável
```

---

## Quick Reference

| Comando | Ação |
|---------|------|
| `scan` | Escanear rede |
| `scan --new-only` | Detectar intrusos |
| `add <MAC>` | Cadastrar dispositivo |
| `remove <MAC>` | Remover dispositivo |
| `list --known` | Ver cadastrados |
| `list --active` | Ver quem está online |
| `monitor` | Monitoramento contínuo |
| `--help` | Ajuda |

---

*Referência Rápida - MAC Monitor v0.2.0*
