#!/bin/bash

# ===========================================
# Kodus Runtime - Docker Up Script
# ===========================================

set -e

echo "🐳 Iniciando Kodus Runtime com Docker..."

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
docker-compose -f tools/docker/docker-compose.yml down 2>/dev/null || true

# Build das imagens
echo "🔨 Fazendo build das imagens..."
docker-compose -f tools/docker/docker-compose.yml build

# Iniciar serviços
echo "🚀 Iniciando serviços..."
docker-compose -f tools/docker/docker-compose.yml up -d

# Aguardar serviços iniciarem
echo "⏳ Aguardando serviços iniciarem..."
sleep 10

# Verificar status
echo "📊 Status dos serviços:"
docker-compose -f tools/docker/docker-compose.yml ps

echo ""
echo "✅ Kodus Runtime iniciado com sucesso!"
echo ""
echo "🌐 URLs de acesso:"
echo "   • Dashboard: http://localhost"
echo "   • API: http://localhost:3201"
echo "   • API Health: http://localhost:3201/api/health"
echo ""
echo "🛑 Para parar: ./tools/docker/docker-down.sh"
echo "📝 Logs: docker-compose -f tools/docker/docker-compose.yml logs -f"
