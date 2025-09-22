#!/bin/bash

# Script para limpar dados de desenvolvimento do Kodus Runtime

echo "🧹 Limpando dados de desenvolvimento..."

# Remover diretórios de dados
echo "Removendo diretórios de dados..."
rm -rf data/
rm -rf crates/core/target/testdb/
rm -rf target/testdb/

# Remover arquivos de build
echo "Removendo arquivos de build..."
rm -rf target/
rm -rf dist/
rm -rf build/

# Remover logs
echo "Removendo logs..."
rm -f *.log
rm -rf logs/

# Remover arquivos temporários
echo "Removendo arquivos temporários..."
find . -name "*.tmp" -delete
find . -name "*.temp" -delete
find . -name "*~" -delete

# Remover arquivos do Node.js (se existirem)
echo "Removendo arquivos Node.js..."
rm -rf node_modules/
rm -f npm-debug.log*
rm -f yarn-debug.log*
rm -f yarn-error.log*

# Remover arquivos de coverage
echo "Removendo arquivos de coverage..."
rm -rf coverage/
rm -f *.profraw

echo "✅ Limpeza concluída!"
echo ""
echo "💡 Dica: Execute 'cargo build' para reconstruir o projeto"
