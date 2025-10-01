#!/bin/bash

# ===========================================
# Kodus Runtime - Docker Dev Script
# ===========================================

set -e

echo "🚀 Iniciando Kodus Runtime em modo desenvolvimento..."

# Verificar se docker-compose existe
if ! command -v docker-compose &> /dev/null; then
    echo "❌ docker-compose não encontrado. Instale o Docker Compose."
    exit 1
fi

# Criar diretório de dados se não existir
mkdir -p data

# Copiar configuração se não existir
if [ ! -f config.json ]; then
    cp config/config.example.json config.json
    echo "📄 Arquivo config.json criado a partir do exemplo"
fi

# Parar containers existentes
echo "🛑 Parando containers existentes..."
docker-compose -f tools/docker/docker-compose.dev.yml down 2>/dev/null || true

# Build das imagens de desenvolvimento
echo "🔨 Fazendo build das imagens de desenvolvimento..."
docker-compose -f tools/docker/docker-compose.dev.yml build

# Iniciar serviços em modo desenvolvimento
echo "🚀 Iniciando serviços em modo desenvolvimento..."
docker-compose -f tools/docker/docker-compose.dev.yml up

echo ""
echo "🛑 Desenvolvimento interrompido pelo usuário"
