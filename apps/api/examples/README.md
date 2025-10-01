# 🚀 Kodus Runtime - Node.js Integration

Este diretório contém exemplos de como usar o Kodus Runtime no Node.js/TypeScript.

## 📋 Pré-requisitos

1. **Build do addon nativo**:
```bash
cd crates/ts-addon
npm install
npm run build
```

2. **Dependências Node.js**:
```bash
npm install express
npm install -D typescript @types/node
```

## 🎯 Exemplos Disponíveis

### 1. **Uso Básico (JavaScript)**
```bash
node examples/nodejs-usage.js
```

**Funcionalidades demonstradas:**
- ✅ Inicialização do runtime
- ✅ Persistência de eventos simples
- ✅ Persistência com metadata completa
- ✅ Busca de eventos por source
- ✅ Estatísticas do store
- ✅ Criação e execução de workflows
- ✅ Configuração de retry policies

### 2. **Uso Avançado (TypeScript)**
```bash
npx ts-node examples/nodejs-usage.ts
```

**Funcionalidades adicionais:**
- ✅ Tipagem forte com interfaces
- ✅ Processamento de eventos tipados
- ✅ Análise de dados de eventos
- ✅ Workflows com validação
- ✅ Retry policies configuráveis

### 3. **API REST (Express.js)**
```bash
node examples/express-app.js
```

**Endpoints disponíveis:**
- `POST /events` - Persistir eventos
- `GET /events/:source` - Buscar eventos por source
- `GET /stats` - Obter estatísticas
- `POST /workflows` - Criar workflows
- `POST /workflows/:id/execute` - Executar workflows
- `GET /health` - Health check

## 🔧 Como Usar

### Inicialização Básica

```javascript
const { KodusRuntime } = require('../crates/ts-addon');

// Inicializar runtime
const runtime = new KodusRuntime('./data');
```

### Persistir Eventos

```javascript
// Evento simples
const eventId = await runtime.persistEvent(
    Buffer.from('{"message": "Hello World"}'),
    'user-service'
);

// Evento com metadata completa
const eventId = await runtime.persistEventWithMetadata(
    Buffer.from('{"payment": {"amount": 100.50}}'),
    'payment-service',
    2, // Priority: High
    'user-123',
    'correlation-456',
    [['environment', 'production']]
);
```

### Buscar Eventos

```javascript
// Buscar por source
const events = await runtime.findEventsBySource('payment-service');

events.forEach(event => {
    console.log(`ID: ${event.id}`);
    console.log(`Source: ${event.source}`);
    console.log(`Priority: ${event.priority}`);
    console.log(`Payload: ${event.payload.toString()}`);
});
```

### Workflows

```javascript
// Criar workflow
const workflowId = await runtime.createWorkflow(
    'payment-processing',
    'Process payment events'
);

// Executar workflow
const processedEvent = await runtime.executeWorkflow(workflowId, eventData);
```

### Estatísticas

```javascript
const stats = await runtime.getStats();
console.log(`Total de eventos: ${stats.totalEvents}`);
```

## 📊 API REST

### Persistir Evento
```bash
curl -X POST http://localhost:3201/events \
  -H "Content-Type: application/json" \
  -d '{
    "payload": {"amount": 100.50, "currency": "USD"},
    "source": "payment-service",
    "priority": 2,
    "userId": "user-123",
    "correlationId": "correlation-456",
    "tags": [["environment", "production"]]
  }'
```

### Buscar Eventos
```bash
curl http://localhost:3201/events/payment-service
```

### Estatísticas
```bash
curl http://localhost:3201/stats
```

### Criar Workflow
```bash
curl -X POST http://localhost:3000/workflows \
  -H "Content-Type: application/json" \
  -d '{
    "name": "payment-validation",
    "description": "Validate payment events"
  }'
```

## 🏗️ Estrutura de Dados

### EventData
```typescript
interface EventData {
    id: string;
    payload: Buffer;
    source: string;
    priority: number; // 0=Low, 1=Normal, 2=High, 3=Critical
    userId?: string;
    correlationId?: string;
    tags: [string, string][];
    timestamp: string; // ISO 8601
    retryCount: number;
}
```

### Stats
```typescript
interface Stats {
    totalEvents: number;
    treeStats?: string;
}
```

## 🔄 Workflows

O sistema suporta workflows com diferentes tipos de steps:

- **Transform**: Modificar eventos
- **Filter**: Filtrar eventos
- **Route**: Roteamento de eventos
- **ExternalCall**: Chamadas externas
- **Delay**: Atrasos no processamento
- **Condition**: Condições de processamento

## ⚙️ Retry Policies

```javascript
const { createRetryPolicy } = require('../crates/ts-addon');

const retryPolicy = createRetryPolicy(
    3,        // max_retries
    1000,     // initial_delay_ms
    10000,    // max_delay_ms
    2.0       // backoff_multiplier
);
```

## 🚨 Tratamento de Erros

```javascript
try {
    const eventId = await runtime.persistEvent(payload, source);
    console.log(`✅ Evento persistido: ${eventId}`);
} catch (error) {
    console.error(`❌ Erro: ${error.message}`);
}
```

## 📈 Monitoramento

O runtime fornece métricas importantes:

- **Total de eventos** no store
- **Estatísticas da árvore** de dados
- **Health checks** do runtime
- **Retry counts** por evento

## 🔧 Configuração

O runtime usa o diretório `./data` por padrão para persistência. Você pode alterar isso:

```javascript
const runtime = new KodusRuntime('/path/to/your/data/directory');
```

## 🎯 Casos de Uso

### 1. **E-commerce**
- Processamento de pagamentos
- Rastreamento de usuários
- Análise de comportamento

### 2. **Microserviços**
- Comunicação entre serviços
- Event sourcing
- CQRS patterns

### 3. **IoT**
- Processamento de sensores
- Análise de dados em tempo real
- Alertas e notificações

### 4. **Analytics**
- Coleta de métricas
- Processamento de logs
- Dashboards em tempo real

## 🚀 Próximos Passos

1. **Implementar mais tipos de workflows**
2. **Adicionar suporte a streaming**
3. **Implementar clustering**
4. **Adicionar métricas avançadas**
5. **Criar dashboard web**

---

**🎉 Agora você pode usar o Kodus Runtime no seu projeto Node.js!** 
