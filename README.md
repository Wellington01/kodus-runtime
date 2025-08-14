# Kodus Runtime

Um sistema de runtime para processamento de eventos com persistência durável, desenvolvido em Rust.

## 🚀 Funcionalidades

### ✅ Implementado

- **Sistema de Eventos Tipados**: Eventos com metadata rica, prioridades e rastreamento
- **Persistência Durável**: Armazenamento usando Sled com operações assíncronas
- **Sistema de Filas**: Filas assíncronas com capacidade configurável
- **Executor Multi-Runtime**: Suporte a Tokio e May (fibers)
- **Sistema de Configuração**: Configuração flexível via JSON
- **Telemetria**: Integração com OpenTelemetry
- **Busca Avançada**: Busca por source, correlation_id e metadata
- **Batching**: Processamento em lote para melhor performance
- **Health Checks**: Monitoramento de saúde do runtime

### 🔄 Em Desenvolvimento

- **Adaptadores**: Kafka, NATS, OpenAI
- **Workflow Engine**: Processamento complexo de eventos
- **Bridge Node.js**: Integração completa com TypeScript/JavaScript

## 📦 Estrutura do Projeto

```
kodus-runtime/
├── crates/
│   ├── core/           # Núcleo do sistema
│   ├── adapters/       # Adaptadores externos
│   └── ts-addon/       # Bridge NAPI
├── examples/           # Exemplos de uso
├── tests/             # Testes
└── xtask/             # Ferramentas de automação
```

## 🛠️ Instalação

```bash
# Clone o repositório
git clone <repository-url>
cd kodus-runtime

# Instale as dependências
cargo build

# Execute os testes
cargo test

# Execute os exemplos
cargo run --example basic
cargo run --example improved
```

## 📁 Organização de Dados

### **Estrutura de Diretórios**
```
kodus-runtime/
├── data/                    # Dados do Sled (não versionado)
│   ├── db                  # Metadados do banco
│   ├── snap.*             # Snapshots dos dados
│   └── blobs/             # Dados binários
├── config.example.json     # Configuração de exemplo
├── scripts/cleanup.sh     # Script de limpeza
└── .gitignore             # Arquivos ignorados pelo Git
```

### **Limpeza de Dados de Desenvolvimento**
```bash
# Limpar dados de desenvolvimento
./scripts/cleanup.sh

# Ou manualmente
rm -rf data/
rm -rf target/testdb/
```

### **Configuração de Dados**
```bash
# Copiar configuração de exemplo
cp config.example.json config.json

# Editar configuração
nano config.json
```

## 📖 Uso Básico

### Criando Eventos

```rust
use kodus_core::queue::{Event, Priority};

// Criar evento básico
let event = Event::new(
    b"dados do evento".to_vec(),
    "meu-servico".to_string(),
);

// Adicionar metadata
let event = event
    .with_priority(Priority::High)
    .with_correlation_id(correlation_id)
    .with_user_id("user-123".to_string())
    .with_tag("environment", "production");
```

### Usando o Store

```rust
use kodus_core::store::DurableStore;

// Abrir store
let store = DurableStore::open("data")?;

// Persistir evento
let id = store.persist_event(&event).await?;

// Buscar por source
let events = store.find_by_source("payment-service")?;

// Buscar por correlation_id
let events = store.find_by_correlation_id(correlation_id)?;
```

### Configuração

```rust
use kodus_core::config::Config;

let config = Config::default();
config.validate()?;

// Ou carregar de arquivo
let config = Config::from_file("config.json")?;
```

## 🔧 Configuração

### Exemplo de `config.json`

```json
{
  "runtime": {
    "executor_type": "Tokio",
    "max_concurrent_tasks": 1000,
    "shutdown_timeout_secs": 30,
    "health_check_interval_secs": 5
  },
  "store": {
  "data_dir": "data",
    "batch_size": 1000,
    "compression_enabled": false,
    "cache_enabled": true,
    "max_cache_size": 10000
  },
  "queue": {
    "capacity": 10000,
    "priority_enabled": true,
    "dead_letter_queue_enabled": true,
    "retry_policy": {
      "max_retries": 3,
      "initial_delay_ms": 1000,
      "max_delay_ms": 30000,
      "backoff_multiplier": 2.0
    }
  },
  "telemetry": {
    "enabled": true,
    "endpoint": "http://localhost:4318",
    "service_name": "kodus-runtime",
    "metrics_enabled": true,
    "tracing_enabled": true
  }
}
```

## 🧪 Testes

```bash
# Executar todos os testes
cargo test

# Executar testes específicos
cargo test test_persist_batch

# Executar com coverage
cargo tarpaulin
```

## 📊 Benchmarks

```bash
# Executar benchmarks
cargo bench

# Executar benchmark específico
cargo bench queue_throughput
```

## 🔍 Monitoramento

### Health Checks

```rust
let health = runtime.health_check().await;
println!("Healthy: {}", health.is_healthy);
println!("Active tasks: {}", health.active_tasks);
```

### Estatísticas do Store

```rust
let stats = store.stats()?;
println!("Total events: {}", stats.total_events);
```

## 🚀 Melhorias Implementadas

### 1. Sistema de Eventos Tipados

- ✅ **Metadata Rica**: Source, correlation_id, user_id, tags
- ✅ **Prioridades**: Low, Normal, High, Critical
- ✅ **Rastreamento**: Timestamp, retry_count
- ✅ **Serialização**: Suporte completo a serde

### 2. Store Melhorado

- ✅ **Operações Assíncronas**: `persist_async()`, `persist_event()`
- ✅ **Batching**: `persist_batch()` para performance
- ✅ **Busca Avançada**: Por source, correlation_id
- ✅ **Cache**: `CachedStore` para melhor performance
- ✅ **Estatísticas**: Métricas do store

### 3. Executor Aprimorado

- ✅ **Controle de Concorrência**: Semaphore para limitar tarefas
- ✅ **Health Checks**: Monitoramento de saúde
- ✅ **Configuração**: Runtime configurável
- ✅ **Graceful Shutdown**: Shutdown controlado

### 4. Sistema de Configuração

- ✅ **JSON**: Configuração via arquivo JSON
- ✅ **Validação**: Validação de configuração
- ✅ **Flexibilidade**: Configuração por componente
- ✅ **Defaults**: Valores padrão sensatos

## 🔮 Roadmap

### Próximas Melhorias

1. **Adaptadores Funcionais**
   - Kafka adapter
   - NATS adapter
   - OpenAI adapter

2. **Workflow Engine**
   - Pipeline de processamento
   - Transformações de dados
   - Filtros e roteamento

3. **Bridge Node.js Completo**
   - APIs JavaScript funcionais
   - TypeScript definitions
   - Exemplos de uso

4. **Recursos de Produção**
   - Clustering
   - Backup/Recovery
   - Segurança (auth/authorization)
   - Monitoramento avançado

## 🤝 Contribuindo

1. Fork o projeto
2. Crie uma branch para sua feature (`git checkout -b feature/AmazingFeature`)
3. Commit suas mudanças (`git commit -m 'Add some AmazingFeature'`)
4. Push para a branch (`git push origin feature/AmazingFeature`)
5. Abra um Pull Request

## 📄 Licença

Este projeto está sob a licença MIT. Veja o arquivo `LICENSE` para mais detalhes.

## 🆘 Suporte

Para dúvidas ou problemas:

1. Abra uma issue no GitHub
2. Consulte a documentação
3. Execute os exemplos para entender o uso

---

**Kodus Runtime** - Processamento de eventos com persistência durável em Rust 🦀
