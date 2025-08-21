#!/bin/bash

# 🧹 OWASP SC Top 10 - Complete Cleanup Script
# Removes all build artifacts and temporary files

echo "🧹 Cleaning up build artifacts and temporary files..."

# Anchor and Rust build artifacts
echo "  📦 Removing Rust/Anchor build files..."
rm -rf target
rm -rf .anchor
rm -f Cargo.lock

# Node.js dependencies and cache
echo "  📦 Removing Node.js files..."
rm -rf node_modules

# Solana validator data
echo "  📦 Removing Solana test data..."
rm -rf test-ledger

# Trident build artifacts
echo "  📦 Removing Trident build files..."
rm -rf trident-tests/target
rm -f trident-tests/Cargo.lock

# Optional: Clean IDE and OS files
echo "  📦 Removing IDE/OS artifacts..."
find . -name ".DS_Store" -delete 2>/dev/null || true
rm -rf .vscode/settings.json 2>/dev/null || true

echo "✅ Cleanup complete!"
echo ""
echo "📁 Clean project structure:"
ls -la | grep -v "^total"
echo ""
echo "🚀 To rebuild everything:"
echo "   npm install && anchor build && anchor deploy"
