# 📊 OpenTelemetry - Observabilidade Completa

Este documento explica como usar o sistema completo de observabilidade baseado em OpenTelemetry implementado no Kodus Runtime.

## 🏗️ Arquitetura de Observabilidade

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Kodus API     │    │   Jaeger UI      │    │   Prometheus    │
│   (Node.js)     │───▶│   (Traces)       │    │   (Metrics)      │
│                 │    │                 │    │                 │
│ • HTTP Spans    │    │ • Request Traces │    │ • HTTP Metrics  │
│ • Business Logic│    │ • Error Tracking │    │ • Performance    │
└─────────────────┘    └─────────────────┘    └─────────────────┘
         │                       ▲                       │
         ▼                       │                       ▼
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│ Runtime (Rust)  │    │   OTLP Collector │    │   Grafana       │
│                 │───▶│                 │───▶│   (Dashboards)   │
│ • DB Operations │    │ • Protocol Buff │    │                 │
│ • Event Processing│  │ • gRPC/HTTP     │    │ • Custom Charts  │
└─────────────────┘    └─────────────────┘    └─────────────────┘
```

## 🚀 Funcionalidades Implementadas

### ✅ Traces Distribuídos
- **Spans automáticos** para todas as operações HTTP
- **Spans customizados** para operações de negócio
- **Context propagation** entre serviços
- **Error tracking** com stack traces

### ✅ Métricas em Tempo Real
- **HTTP metrics**: requests, duration, errors
- **Business metrics**: events processed, workflows executed
- **Performance metrics**: latency, throughput
- **Resource metrics**: memory, CPU

### ✅ Logs Estruturados
- **JSON formatting** para todos os logs
- **Correlation IDs** linking logs to traces
- **Error context** preservation
- **Log levels** configuráveis

## 🔧 Como Configurar

### 1. Copie a configuração de exemplo
```bash
cp config/otel.example.env .env
```

### 2. Configure o OTLP Collector
```bash
# Para desenvolvimento local, use Jaeger
docker run -d --name jaeger \
  -p 16686:16686 \
  -p 4317:4317 \
  -p 4318:4318 \
  jaegertracing/all-in-one:latest
```

### 3. Configure as variáveis de ambiente
```bash
# .env
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
OTEL_SERVICE_NAME=kodus-runtime
OTEL_TRACES_EXPORTER=otlp
OTEL_METRICS_EXPORTER=otlp
```

### 4. Execute com observabilidade
```bash
# API com tracing
pnpm run dev:api

# Dashboard
pnpm run dev:dashboard
```

## 📈 Monitoramento em Ação

### Traces - Jaeger UI
Acesse http://localhost:16686 para ver:
- **Request traces** completos
- **Service dependencies**
- **Error traces** com contexto
- **Performance bottlenecks**

### Métricas - Prometheus
```bash
# Query examples
http_requests_total{method="POST"}
http_request_duration_seconds{quantile="0.95"}
event_persist_duration{source="user-service"}
```

### Dashboards - Grafana
- **HTTP Performance**: Latência por endpoint
- **Error Rates**: Taxas de erro por serviço
- **Throughput**: Requests por segundo
- **Business Metrics**: Eventos processados

## 🛠️ Como Usar no Código

### Rust - Macros de Tracing

```rust
use kodus_core::telemetry::{trace_operation, record_metric};

// Span automático
let span = trace_operation!("process_payment",
    "user.id" => user_id,
    "amount" => payment_amount
);

// Métrica customizada
record_metric!("payment_processed", 1.0,
    "currency" => "BRL",
    "method" => "credit_card"
);
```

### Node.js - Telemetry Service

```typescript
import { telemetry, startSpan } from './telemetry'

// Span para operação customizada
const span = startSpan('user_registration', {
  'user.email': email,
  'user.plan': plan
})

// Middleware automático (já configurado)
app.use(telemetry.createRequestMiddleware())
```

## 📊 Métricas Disponíveis

### HTTP Metrics
- `http_requests_total` - Total de requests
- `http_request_duration_seconds` - Duração dos requests
- `http_requests_errors_total` - Total de erros

### Business Metrics
- `event_persist_duration` - Tempo para persistir eventos
- `events_processed_total` - Total de eventos processados
- `workflows_executed_total` - Total de workflows executados

### Performance Metrics
- `db_operation_duration` - Tempo de operações de DB
- `memory_usage_bytes` - Uso de memória
- `cpu_usage_percent` - Uso de CPU

## 🔍 Troubleshooting

### Verificar se está funcionando
```bash
# Logs devem mostrar traces
curl -X POST http://localhost:3000/api/events \
  -H "Content-Type: application/json" \
  -d '{"payload":{"test":"data"},"source":"debug"}'

# Verificar Jaeger UI
open http://localhost:16686
```

### Problemas comuns
```bash
# OTLP Collector não responde
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318

# Traces não aparecem
OTEL_TRACES_EXPORTER=console,otlp

# Métricas não são exportadas
OTEL_METRIC_EXPORT_INTERVAL=5000
```

## 🎯 Exemplos de Uso

### 1. Rastreamento de Request Completo
```bash
# 1. Fazer request
curl -X POST http://localhost:3000/api/events \
  -d '{"payload":{"user":"123"},"source":"auth"}'

# 2. Ver trace no Jaeger
# - HTTP request span
# - Database operation span
# - Business logic span
```

### 2. Monitoramento de Performance
```bash
# Query no Prometheus
rate(http_requests_total[5m])
histogram_quantile(0.95, rate(http_request_duration_seconds[5m]))
```

### 3. Alerting baseado em métricas
```yaml
# Alert se taxa de erro > 5%
- alert: HighErrorRate
  expr: rate(http_requests_errors_total[5m]) / rate(http_requests_total[5m]) > 0.05
  labels:
    severity: warning
```

## 🚀 Próximos Passos

### Melhorias Planejadas
- [ ] **Frontend telemetry** - User interactions
- [ ] **Custom dashboards** - Métricas de negócio
- [ ] **Distributed tracing** - Multi-service
- [ ] **Log aggregation** - ELK stack
- [ ] **Synthetic monitoring** - Health checks automáticos

### Integrações Futuras
- [ ] **Grafana Cloud** - SaaS monitoring
- [ ] **DataDog** - Enterprise monitoring
- [ ] **New Relic** - Application performance
- [ ] **AWS X-Ray** - Cloud-native tracing

## 📚 Referências

- [OpenTelemetry Documentation](https://opentelemetry.io/docs/)
- [Jaeger Tracing](https://www.jaegertracing.io/)
- [Prometheus Metrics](https://prometheus.io/docs/)
- [Grafana Dashboards](https://grafana.com/docs/)

---

**🎉 Sua aplicação agora tem observabilidade enterprise-grade!**

Todos os requests, operações de negócio e métricas de performance são automaticamente rastreados e monitorados em tempo real.
