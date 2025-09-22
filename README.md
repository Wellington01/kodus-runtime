# Kodus Runtime

Um sistema completo de processamento de eventos com persistência durável, desenvolvido como monorepo com Rust, Node.js e React.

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

## 🔐 Autenticação e Segurança

### **Sistema JWT Completo**
- ✅ **Login/Register**: Autenticação de usuários
- ✅ **Refresh Tokens**: Renovação automática de sessão
- ✅ **Role-based Access**: Controle de permissões (Admin/User/Service)
- ✅ **Protected Routes**: Todas as rotas críticas protegidas
- ✅ **Token Validation**: Verificação automática de tokens

### **Como Usar:**

#### **1. Login**
```bash
curl -X POST http://localhost:3201/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email": "admin@kodus.dev", "password": "admin123"}'
```

#### **2. Usar Token**
```bash
curl -X POST http://localhost:3201/api/events \
  -H "Authorization: Bearer YOUR_ACCESS_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"payload": {"test": "data"}, "source": "demo"}'
```

#### **3. Refresh Token**
```bash
curl -X POST http://localhost:3201/api/auth/refresh \
  -H "Content-Type: application/json" \
  -d '{"refreshToken": "YOUR_REFRESH_TOKEN"}'
```

### **Usuários Padrão:**
- **Admin**: `admin@kodus.dev` / `admin123`
- **Criar novos usuários** via `/api/auth/register`

### **Rotas Protegidas:**
- ✅ `POST /api/events` - Requer autenticação
- ✅ `GET /api/events/*` - Requer autenticação
- ✅ `POST /api/workflows/*` - Requer autenticação
- ✅ `GET /api/auth/me` - Requer autenticação

### **Rotas Públicas:**
- ✅ `POST /api/auth/login` - Login público
- ✅ `POST /api/auth/register` - Registro público
- ✅ `POST /api/auth/refresh` - Refresh token
- ✅ `GET /api/health` - Health check

## 📦 Estrutura do Monorepo

```
kodus-runtime/
├── 📁 apps/                    # Todas as aplicações
│   ├── api/                   # API Node.js (Elysia)
│   ├── dashboard/            # Dashboard React (Vite)
│   ├── runtime/              # Runtime Rust (event-driven)
│   ├── queue-worker/         # Worker de filas
│   ├── event-processor/      # Processador de eventos
│   └── cli/                  # CLI tool
├── 📁 packages/               # Pacotes compartilhados
│   ├── ui/                   # Componentes React
│   ├── types/                # TypeScript types
│   ├── utils/                # Utilitários
│   └── config/               # Configurações
├── 📁 tools/                  # Ferramentas de desenvolvimento
│   ├── scripts/              # Scripts de automação
│   ├── docker/               # Configurações Docker
│   ├── ci/                   # CI/CD
│   └── xtask/                # Ferramentas Rust
├── 📁 docs/                   # Documentação
└── 📁 config/                 # Configurações globais
```

## 🛠️ Instalação e Setup

### **Pré-requisitos**
- **Node.js 22+**: [Download aqui](https://nodejs.org/)
- **Rust 1.70+**: [Instalação](https://rustup.rs/)
- **Docker**: [Download aqui](https://docker.com/)
- **Docker Compose**: [Download aqui](https://docs.docker.com/compose/install/)

## 🐳 **Método Fácil: Docker (Recomendado)**

### **Executar com Docker Compose**

```bash
# 1. Clone o repositório
git clone <repository-url>
cd kodus-runtime

# 2. Iniciar tudo com um comando (MÉTODO MAIS FÁCIL)
npm run docker:up

# Ou para desenvolvimento (hot-reload)
npm run docker:dev
```

**URLs de acesso:**
- **Dashboard**: http://localhost
- **API**: http://localhost:3201
- **API Health**: http://localhost:3201/api/health

**Parar:**
```bash
npm run docker:down
```

### **Serviços Docker:**
- ✅ **API Node.js** (porta 3201)
- ✅ **Dashboard React** (porta 80)
- ✅ **Runtime Rust** (container)
- ✅ **Volumes persistentes** (dados)

---

## 🛠️ **Método Manual: Desenvolvimento Local**

### **Instalação Passo-a-Passo**

```bash
# 1. Clone o repositório
git clone <repository-url>
cd kodus-runtime

# 2. Configure variáveis de ambiente
cp config/environment.example .env
# Edite .env com suas configurações

# 3. Instalar dependências Node.js
yarn install

# 4. Build do runtime Rust
cargo build --release

# 5. Executar tudo em desenvolvimento
yarn run dev:all
```

### **Configuração de Ambiente**

#### **Arquivo .env**
```bash
# Copie o arquivo de exemplo
cp config/environment.example .env

# Configure as seguintes variáveis:
PORT=3000
JWT_ACCESS_SECRET=your-secret-key-here
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
```

#### **Usuários Padrão**
- **Email**: `admin@kodus.dev`
- **Senha**: `admin123`
- **Role**: Admin

### **Executar Serviços Individualmente**

```bash
# API apenas
yarn dev:api        # http://localhost:3201

# Dashboard apenas
yarn dev:dashboard  # http://localhost:5173

# Tudo junto
yarn dev:all        # Ambos simultaneamente
```

### **Verificar Instalação**

```bash
# 1. Verificar se a API está rodando
curl http://localhost:3201/api/health

# 2. Fazer login
curl -X POST http://localhost:3201/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email": "admin@kodus.dev", "password": "admin123"}'

# 3. Criar um evento (com token)
curl -X POST http://localhost:3201/api/events \
  -H "Authorization: Bearer YOUR_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"payload": {"test": "ok"}, "source": "setup-test"}'
```

### **Comandos Docker (Scripts NPM)**

```bash
# Produção
npm run docker:up     # Subir tudo
npm run docker:down   # Parar tudo
npm run docker:build  # Build das imagens

# Desenvolvimento (hot-reload)
npm run docker:dev    # Subir em modo dev

# Monitoramento
npm run docker:logs   # Ver logs em tempo real
npm run docker:status # Status dos containers

# Limpeza
npm run docker:clean  # Limpar tudo (containers, volumes, imagens)
```

### **Comandos Docker (Direto)**

```bash
# Produção
./tools/docker/docker-up.sh     # Subir tudo
./tools/docker/docker-down.sh   # Parar tudo

# Desenvolvimento (hot-reload)
./tools/docker/docker-dev.sh    # Subir em modo dev

# Logs
docker-compose -f tools/docker/docker-compose.yml logs -f

# Status
docker-compose -f tools/docker/docker-compose.yml ps
```

### **Comandos Locais**

```bash
# Desenvolvimento
yarn dev:api        # API apenas
yarn dev:dashboard  # Dashboard apenas
yarn dev:all        # Ambos

# Build
yarn build          # Node.js apenas
yarn build:all      # Node.js + Rust

# Quality assurance
yarn check          # Lint + format + type-check
yarn fix           # Correção automática
yarn clean         # Limpeza completa
```

Acesse:
- **API**: http://localhost:3201
- **Dashboard**: http://localhost:5173
- **API Docs**: http://localhost:3201/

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
