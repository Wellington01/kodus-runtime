#!/bin/bash

# ===========================================
# Kodus Runtime - Docker Down Script
# ===========================================

echo "🛑 Parando Kodus Runtime..."

# Parar containers
docker-compose -f tools/docker/docker-compose.yml down

echo "✅ Kodus Runtime parado com sucesso!"
