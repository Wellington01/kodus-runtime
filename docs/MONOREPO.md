# 🏗️ Monorepo Structure - Kodus Runtime

Este documento descreve a estrutura do monorepo e como trabalhar com ele.

## 📁 Estrutura do Monorepo

```
kodus-runtime/
├── 📁 apps/                    # Todas as aplicações que rodam
│   ├── api/                   # API Node.js (Elysia)
│   ├── dashboard/            # Dashboard React (Vite)
│   ├── runtime/              # Runtime Rust (event-driven)
│   ├── queue-worker/         # Worker de filas (futuro)
│   ├── event-processor/      # Processador de eventos (futuro)
│   └── cli/                  # CLI tool (futuro)
├── 📁 packages/               # Pacotes compartilhados
│   ├── ui/                   # Componentes React
│   ├── types/                # TypeScript types
│   ├── utils/                # Utilitários compartilhados
│   └── config/               # Configurações compartilhadas
├── 📁 tools/                  # Ferramentas de desenvolvimento
│   ├── scripts/              # Scripts de automação
│   ├── docker/               # Configurações Docker
│   ├── ci/                   # CI/CD
│   └── xtask/                # Ferramentas Rust
├── 📁 docs/                   # Documentação
└── 📁 config/                 # Configurações globais
```

## 🚀 Tecnologias

### Backend
- **Rust**: Runtime principal e processamento de filas
- **Node.js + Elysia**: API REST moderna e rápida
- **NAPI**: Bridge entre Rust e Node.js

### Frontend
- **React + Vite**: Dashboard moderno e rápido
- **React Query**: Gerenciamento de estado server
- **Tailwind CSS**: Estilização utilitária
- **TypeScript**: Tipagem estática

### Ferramentas
- **Cargo**: Gerenciamento de dependências Rust
- **pnpm**: Gerenciamento de dependências Node.js
- **Turbo**: Build system e task runner
- **Docker**: Containerização

## 🛠️ Como Trabalhar com o Monorepo

### Instalação

```bash
# Instalar dependências
pnpm install

# Build do runtime Rust
cargo build --release
```

### Desenvolvimento

```bash
# Desenvolver tudo
pnpm run dev:all

# Ou desenvolver individualmente
pnpm run dev:api       # API Elysia (porta 3000)
pnpm run dev:dashboard # Dashboard React (porta 5173)
```

### Build

```bash
# Build de tudo
pnpm run build

# Build individual
pnpm --filter @kodus/api build
pnpm --filter @kodus/dashboard build
```

## 📦 Workspaces

### Cargo (Rust)
```toml
[workspace]
members = [
  "services/runtime/crates/core",
  "services/runtime/crates/adapters",
  "services/runtime/crates/ts-addon",
  "tools/xtask"
]
```

### pnpm (Node.js)
```yaml
packages:
  - "apps/*"
  - "packages/*"
  - "services/*/packages"
  - "tools/*"
```

## 🔧 Scripts Disponíveis

### Root Scripts
```json
{
  "build": "turbo build",
  "dev": "turbo dev",
  "test": "turbo test",
  "lint": "turbo lint",
  "format": "turbo format",
  "clean": "turbo clean && rm -rf node_modules",
  "install:all": "pnpm install",
  "build:services": "cargo build --release",
  "dev:api": "pnpm --filter @kodus/api dev",
  "dev:dashboard": "pnpm --filter @kodus/dashboard dev",
  "dev:all": "concurrently \"pnpm dev:api\" \"pnpm dev:dashboard\""
}
```

## 📋 Convenções

### Nomes de Pacotes
- **Apps**: `@kodus/{nome}` (ex: `@kodus/api`, `@kodus/dashboard`)
- **Packages**: `@kodus/{nome}` (ex: `@kodus/ui`, `@kodus/types`)

### Commits
```bash
feat: add new feature
fix: bug fix
docs: documentation
style: formatting
refactor: code restructuring
test: testing
chore: maintenance
```

### Branches
- `main`: Branch principal
- `feat/*`: Novas funcionalidades
- `fix/*`: Correções de bugs
- `docs/*`: Documentação
- `refactor/*`: Refatoração

## 🔗 Dependências Internas

### Apps podem depender de:
- Packages (`@kodus/ui`, `@kodus/types`)
- Services (através de APIs)

### Services podem depender de:
- Outros services (através de APIs)
- Packages compartilhados

### Packages podem depender de:
- Outros packages
- Bibliotecas externas

## 🐳 Docker

### Desenvolvimento
```bash
# Build da imagem
docker build -t kodus-runtime:dev .

# Rodar em modo desenvolvimento
docker run -p 3000:3000 -p 5173:5173 kodus-runtime:dev
```

### Produção
```bash
# Build otimizado
docker build -t kodus-runtime:latest --target production .

# Rodar em produção
docker run -p 3000:3000 kodus-runtime:latest
```

## 📊 CI/CD

### GitHub Actions
```yaml
# .github/workflows/ci.yml
name: CI
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions/setup-node@v3
      - uses: actions/setup-rust@v1
      - run: pnpm install
      - run: cargo build
      - run: pnpm test
```

## 🎯 Próximos Passos

1. **Criar packages compartilhados** (`@kodus/ui`, `@kodus/types`)
2. **Configurar Docker** para desenvolvimento
3. **Setup CI/CD** com GitHub Actions
4. **Adicionar testes** automatizados
5. **Documentar APIs** com OpenAPI/Swagger
6. **Implementar autenticação** no dashboard
7. **Adicionar monitoramento** (logs, métricas)

## ❓ FAQ

### Como adicionar um novo package?
1. Criar pasta em `packages/`
2. Criar `package.json` com nome `@kodus/{nome}`
3. Adicionar ao `pnpm-workspace.yaml`
4. Exportar no `package.json` raiz se necessário

### Como adicionar um novo service?
1. Criar pasta em `services/`
2. Configurar build apropriado (Rust/Cargo ou Node.js)
3. Adicionar scripts no `package.json` raiz
4. Documentar APIs e contratos

### Como trabalhar com dependências circulares?
- Evitar dependências circulares
- Usar injeção de dependência
- Separar responsabilidades em packages distintos
- Comunicar via APIs (não imports diretos)

---

**Precisa de ajuda?** Abra uma issue ou consulte a documentação específica de cada componente.
