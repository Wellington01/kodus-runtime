# Kodus Runtime - Cursor Rules

Este diretório contém as regras específicas do projeto Kodus Runtime para o Cursor IDE.

## Estrutura das Regras

```
.cursor/rules/
├── README.md           # Este arquivo
├── project.mdc         # Regras gerais do projeto
├── api.mdc             # Regras específicas da API Elysia
├── dashboard.mdc       # Regras específicas do Dashboard React
├── runtime.mdc         # Regras específicas do Runtime Rust
├── packages.mdc        # Regras específicas dos pacotes compartilhados
└── testing.mdc         # Regras para testes e qualidade
```

## Como as Regras Funcionam

O Cursor aplicará automaticamente as regras apropriadas baseado em:

- **Arquivo atual**: Qual arquivo você está editando
- **Pasta**: Qual parte do projeto (apps/api, packages/config, etc.)
- **Linguagem**: TypeScript, JavaScript, Rust, etc.
- **Padrões de arquivo**: *.test.ts, *.component.tsx, etc.

## Convenções dos Arquivos .mdc

Cada arquivo `.mdc` (Markdown Cursor) usa frontmatter YAML:

```yaml
---
description: Descrição da regra
globs: **/*.ts          # Padrões de arquivo onde aplicar
alwaysApply: true       # Se deve aplicar sempre (opcional)
---
```

## Regras Atuais

### 📋 project.mdc
- **Aplicação**: Todo o projeto (`**/*`)
- **Sempre ativa**: `alwaysApply: true`
- **Conteúdo**: Estrutura monorepo, convenções de nomenclatura

### 🚀 api.mdc
- **Aplicação**: `apps/api/**/*.{ts,js}`
- **Foco**: API Elysia, REST, autenticação, telemetria

### ⚛️ dashboard.mdc
- **Aplicação**: `apps/dashboard/**/*.{tsx,ts,jsx,js}`
- **Foco**: React, hooks, componentes, Tailwind

### 🦀 runtime.mdc
- **Aplicação**: `apps/runtime/**/*.rs`
- **Foco**: Rust, async, error handling, performance

### 📦 packages.mdc
- **Aplicação**: `packages/**/*.{ts,js}`
- **Foco**: Tipos, utilitários, configuração

### 🧪 testing.mdc
- **Aplicação**: `**/*.{test,spec}.{ts,js,tsx,jsx,rs}`
- **Foco**: Testes unitários, integração, performance

## Boas Práticas

### ✅ Recomendado
- **Regras específicas**: Use globs específicos para contexto
- **Exemplos práticos**: Inclua código real
- **Descrições claras**: Explique o "porquê"
- **Atualização regular**: Revise periodicamente

### ❌ Evite
- **Regras muito genéricas**: "escreva código bom"
- **Regras conflitantes**: Entre diferentes arquivos
- **Regras desatualizadas**: Mantenha sincronizadas
- **Regras sem contexto**: Sempre especifique quando aplicar

## Adicionando Novas Regras

Para adicionar regras específicas:

1. **Crie um novo arquivo `.mdc`** no diretório `.cursor/rules/`
2. **Defina o frontmatter** com descrição e globs
3. **Escreva regras claras** com exemplos
4. **Teste as regras** editando arquivos relevantes

### Exemplo de Nova Regra

```markdown
---
description: Regras para arquivos de configuração
globs: **/*.{config,env}.{ts,js,json}
---

# Configurações - Regras Específicas

## Validação
- Sempre valide configurações de ambiente
- Forneça valores padrão sensatos
- Use TypeScript para type safety
```

## Troubleshooting

### Regras não aparecem
- Verifique se os globs correspondem ao arquivo
- Confirme se o arquivo `.mdc` está correto
- Reinicie o Cursor se necessário

### Regras conflitantes
- Regras mais específicas têm prioridade
- `alwaysApply: true` força aplicação
- Revise sobreposições de globs

### Performance
- Mantenha regras concisas
- Evite globs muito amplos desnecessariamente
- Use `alwaysApply` apenas quando essencial

---

**Dica**: O Cursor mostra as regras aplicáveis no painel lateral quando você edita arquivos. Use isso para verificar se suas regras estão funcionando corretamente!
