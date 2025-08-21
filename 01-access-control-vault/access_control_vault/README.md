# OWASP SC Top 10: Access Control Vulnerabilities

A comprehensive demonstration of access control vulnerabilities in Solana smart contracts, featuring both secure and vulnerable implementations with working exploit tests.

## 🎯 Project Overview

This project demonstrates **OWASP Smart Contract Top 10** vulnerabilities, specifically:
- **SC01: Access Control Issues**

### Key Features
- ✅ **Secure Implementation** (`vault_safe`) - Best practices with proper access controls
- 🚨 **Vulnerable Implementation** (`vault_unsafe`) - Multiple exploitable program-level flaws  
- 🧪 **Working Exploit Tests** - Demonstrate real attack scenarios
- 🔍 **Trident Fuzzing** - Automated vulnerability discovery framework

## 📁 Project Structure

```
access_control_vault/
├── programs/
│   ├── vault_safe/          # Secure implementation
│   └── vault_unsafe/        # Vulnerable implementation
├── tests/
│   ├── access_control_vault.js      # Tests for secure vault
│   └── vault_vulnerabilities.js    # Exploit tests for vulnerabilities
├── trident-tests/           # Fuzzing framework setup
└── README.md
```

## 🔒 Secure Implementation (`vault_safe`)

**Key Security Features:**
- **Program Derived Addresses (PDAs)** - Deterministic account ownership
- **Proper Access Controls** - Owner verification through account constraints
- **Anchor Framework** - Compile-time security guarantees

### Security Measures
```rust
#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"vault", owner.key().as_ref()],
        bump,
        has_one = owner
    )]
    pub vault: Account<'info, Vault>,
    pub owner: Signer<'info>,
}
```

## 🚨 Vulnerable Implementation (`vault_unsafe`)

**Demonstrates 4 Critical Program-Level Vulnerabilities:**

### 1. **Inverted Logic Vulnerability** ✅ **EXPLOITABLE**
```rust
// WRONG: Allows anyone EXCEPT the owner to withdraw!
require!(vault.owner != ctx.accounts.signer.key(), VaultError::Unauthorized);
```
**Attack Vector:** Any signer who is NOT the vault owner can drain funds

### 2. **Admin Bypass Vulnerability** ✅ **EXPLOITABLE** 
```rust
// WRONG: Anyone who isn't the fake admin can act as admin
let fake_admin = Pubkey::from_str("11111111111111111111111111111111").unwrap();
require!(ctx.accounts.admin.key() != fake_admin, VaultError::Unauthorized);
```
**Attack Vector:** 99.99% of users can bypass admin checks

### 3. **Time-Based Bypass Vulnerability** ✅ **EXPLOITABLE**
```rust
// WRONG: Only blocks withdrawals for 1 second per day!
require!(current_time % 86400 != 0, VaultError::Unauthorized);
```
**Attack Vector:** Vulnerable 99.99% of the time (86399/86400 seconds per day)

### 4. **Complete Bypass Vulnerability**
```rust
// WRONG: No authorization checks at all
pub fn withdraw_no_check(ctx: Context<WithdrawNoCheck>, amount: u64) -> Result<()> {
    // No checks - anyone can withdraw from any vault!
}
```
**Attack Vector:** Total absence of access control

## 🧪 Exploit Demonstrations

### **Confirmed Working Exploits:**

#### **Test 1: Inverted Logic Attack**
```bash
✅ VULNERABILITY CONFIRMED: Bob withdrew 500 tokens due to inverted logic!
💰 Remaining balance: 500
```

#### **Test 2: Admin Bypass Attack**  
```bash
✅ VULNERABILITY CONFIRMED: Admin bypass successful!
💰 Remaining balance after attack: 1000
```

#### **Test 3: Time-Based Attack**
```bash
✅ VULNERABILITY CONFIRMED: Time-based bypass successful!  
💰 Remaining balance after attack: 1500
```

## 🚀 Quick Start

### Prerequisites
```bash
# Install Rust, Solana, and Anchor
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sh -c "$(curl -sSfL https://release.solana.com/v1.18.17/install)"
npm install -g @coral-xyz/anchor-cli
```

### Setup
```bash
# Clone and navigate
cd 01-access-control-vault/access_control_vault

# Install dependencies  
npm install

# Build programs
anchor build

# Start local validator (in background)
solana-test-validator --reset &

# Deploy programs
anchor deploy
```

### Run Tests

#### **Test Secure Implementation**
```bash
export ANCHOR_WALLET=~/.config/solana/id.json
npx mocha tests/access_control_vault.js --timeout 60000
```

#### **Test Vulnerabilities (Exploit Tests)**
```bash
export ANCHOR_WALLET=~/.config/solana/id.json
npx mocha tests/vault_vulnerabilities.js --timeout 60000
```

#### **Expected Exploit Results:**
```
🚨 Testing inverted logic vulnerability
✅ VULNERABILITY CONFIRMED: Bob withdrew 500 tokens due to inverted logic!

🚨 Testing admin bypass vulnerability  
✅ VULNERABILITY CONFIRMED: Admin bypass successful!

🚨 Testing time-based bypass vulnerability
✅ VULNERABILITY CONFIRMED: Time-based bypass successful!
```

## 🔍 Fuzzing with Trident

### Setup Trident Fuzzing
```bash
# Install Trident
cargo install trident-cli

# Install protobuf (required)
brew install protobuf  # macOS
# sudo apt-get install protobuf-compiler  # Linux

# Run fuzzing tests
cd trident-tests
trident fuzz run fuzz_0
```

### Fuzzing Focus
- **Account Mismatch Testing** - Test all possible account combinations
- **Authorization Logic Flaws** - Discover logic inversions and bypasses  
- **Access Control Bypass** - Find unauthorized access patterns

## 🎯 Educational Value

### **Security Lessons Learned:**

#### **❌ Common Mistakes:**
1. **Logic Inversions** - Using `!=` instead of `==` in security checks
2. **Fake Security** - Implementing checks that don't actually protect  
3. **Time Dependencies** - Relying on timing for security (unreliable)
4. **Missing Validation** - Forgetting to implement access controls entirely

#### **✅ Security Best Practices:**
1. **Use PDAs** - Leverage deterministic account generation
2. **Anchor Constraints** - Let the framework handle validation
3. **Explicit Checks** - Always verify ownership explicitly
4. **Test Thoroughly** - Include negative test cases

### **Vulnerability Mapping to OWASP SC Top 10:**

| Vulnerability | OWASP Category | Impact | Likelihood |
|---------------|----------------|--------|------------|
| Inverted Logic | SC01: Access Control | High | High |
| Admin Bypass | SC01: Access Control | High | High |  
| Time-Based Bypass | SC01: Access Control | High | High |
| Complete Bypass | SC01: Access Control | Critical | High |

## 🛡️ Mitigation Strategies

### **For Each Vulnerability Type:**

#### **1. Logic Inversions**
```rust
// ❌ WRONG
require!(vault.owner != signer.key(), Error::Unauthorized);

// ✅ CORRECT  
require_keys_eq!(vault.owner, signer.key(), Error::Unauthorized);
```

#### **2. Fake Security Checks**
```rust
// ❌ WRONG - Meaningless check
require!(admin.key() != fake_pubkey, Error::Unauthorized);

// ✅ CORRECT - Real authorization
require_keys_eq!(vault.owner, admin.key(), Error::Unauthorized);
```

#### **3. Time Dependencies**  
```rust
// ❌ WRONG - Time-based security
require!(timestamp % 86400 != 0, Error::Unauthorized);

// ✅ CORRECT - Cryptographic proof
require_keys_eq!(vault.owner, signer.key(), Error::Unauthorized);
```

## 📊 Test Results Summary

| Test Case | Status | Attack Success | Security Level |
|-----------|--------|----------------|----------------|
| Secure Vault | ✅ Pass | ❌ Blocked | 🔒 Secure |
| Inverted Logic | 🚨 Vuln | ✅ Success | 💥 Critical |
| Admin Bypass | 🚨 Vuln | ✅ Success | 💥 Critical |  
| Time-Based Bypass | 🚨 Vuln | ✅ Success | 💥 Critical |

## 🎓 Learning Outcomes

After working through this project, you will understand:

- ✅ **How to identify** access control vulnerabilities in smart contracts
- ✅ **How to exploit** program-level logic flaws  
- ✅ **How to prevent** common authorization mistakes
- ✅ **How to use** fuzzing tools for vulnerability discovery
- ✅ **How to implement** secure access control patterns

## 🔗 Resources

- [OWASP Smart Contract Top 10](https://owasp.org/www-project-smart-contract-top-10/)
- [Anchor Framework Documentation](https://anchor-lang.com/)
- [Trident Fuzzing Documentation](https://ackee.xyz/trident/docs/latest/)
- [Solana Security Best Practices](https://docs.solana.com/developing/programming-model/security)

## ⚠️ Disclaimer

**FOR EDUCATIONAL PURPOSES ONLY**

This project contains intentionally vulnerable code designed for security education and research. DO NOT deploy the vulnerable contracts (`vault_unsafe`) to any live network. Always follow security best practices when developing production smart contracts.

---

**🎯 Happy Security Testing!** 🛡️