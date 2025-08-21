#!/bin/bash

# 🔧 OWASP SC Top 10 - Program ID Sync Script
# Automatically syncs program IDs after deployment to fix DeclaredProgramIdMismatch errors

echo "🔧 Syncing Program IDs after deployment..."
echo ""

# Get current deployed program IDs
VAULT_SAFE_ID=$(solana-keygen pubkey target/deploy/access_control_vault-keypair.json)
VAULT_UNSAFE_ID=$(solana-keygen pubkey target/deploy/vault_unsafe-keypair.json)

echo "📋 Current Deployed Program IDs:"
echo "   vault_safe: $VAULT_SAFE_ID"
echo "   vault_unsafe: $VAULT_UNSAFE_ID"
echo ""

# Update Anchor.toml
echo "🔄 Updating Anchor.toml..."
sed -i.bak "s/vault_safe = \".*\"/vault_safe = \"$VAULT_SAFE_ID\"/" Anchor.toml
sed -i.bak "s/vault_unsafe = \".*\"/vault_unsafe = \"$VAULT_UNSAFE_ID\"/" Anchor.toml

# Update vault_safe program declaration
echo "🔄 Updating programs/vault_safe/src/lib.rs..."
sed -i.bak "s/declare_id!(\".*\")/declare_id!(\"$VAULT_SAFE_ID\")/" programs/vault_safe/src/lib.rs

# Update vault_unsafe program declaration  
echo "🔄 Updating programs/vault_unsafe/src/lib.rs..."
sed -i.bak "s/declare_id!(\".*\")/declare_id!(\"$VAULT_UNSAFE_ID\")/" programs/vault_unsafe/src/lib.rs

# Update Trident configuration
echo "🔄 Updating trident-tests/Trident.toml..."
sed -i.bak "s/address = \".*\"/address = \"$VAULT_SAFE_ID\"/" trident-tests/Trident.toml
sed -i.bak2 "s/address = \".*\"/address = \"$VAULT_UNSAFE_ID\"/" trident-tests/Trident.toml

# Update all Trident instruction files
echo "🔄 Updating Trident instruction files..."
find trident-tests/fuzz_0/instructions/ -name "*.rs" -exec sed -i.bak "s/#\[program_id(\".*\")/#[program_id(\"$VAULT_SAFE_ID\")/" {} \;
find trident-tests/fuzz_0/instructions/ -name "*unsafe*.rs" -exec sed -i.bak "s/#\[program_id(\".*\")/#[program_id(\"$VAULT_UNSAFE_ID\")/" {} \;
find trident-tests/fuzz_0/instructions/ -name "*no_check*.rs" -exec sed -i.bak "s/#\[program_id(\".*\")/#[program_id(\"$VAULT_UNSAFE_ID\")/" {} \;

# Clean up backup files
echo "🧹 Cleaning up backup files..."
find . -name "*.bak*" -delete

echo ""
echo "✅ Program ID sync complete!"
echo ""
echo "📋 Updated files:"
echo "   - Anchor.toml"
echo "   - programs/vault_safe/src/lib.rs"  
echo "   - programs/vault_unsafe/src/lib.rs"
echo "   - trident-tests/Trident.toml"
echo "   - trident-tests/fuzz_0/instructions/*.rs"
echo ""
echo "🚀 You can now run tests without DeclaredProgramIdMismatch errors!"
echo ""
echo "Next steps:"
echo "   anchor build && anchor deploy"
echo "   npm run test:vulnerabilities"
