# 🚀 Quick Start Guide

## 🏃‍♂️ Complete Setup & Test Sequence

### 1. **Build Programs**
```bash
cd 01-access-control-vault/access_control_vault
npm install && anchor build
```

### 2. **Start Local Validator**
```bash
pkill -f solana-test-validator
solana-test-validator --reset &
```

### 3. **Deploy Programs**
```bash
anchor deploy
```

### 4. **Sync Program IDs**
```bash
npm run syncids
```
*Fixes DeclaredProgramIdMismatch errors by syncing deployed IDs with source code*

### 5. **Run Tests**
```bash
npm run test:safe
npm run test:vulnerabilities
```

### 6. **Run Fuzzing**
```bash
npm run fuzz
```
*Runs automated vulnerability discovery on both safe and unsafe programs*

## 🔍 Advanced Fuzzing

### **Understanding Test Types: Mocha vs Fuzzing**

| Test Type | Purpose | What It Catches | When To Use |
|-----------|---------|-----------------|-------------|
| **Mocha Tests** | **Deterministic exploits** | ✅ Logic flaws<br/>✅ Access control bugs<br/>✅ Business rule violations | **Security validation**<br/>Prove specific vulnerabilities exist |
| **Fuzzing** | **Random input testing** | ✅ Crashes & panics<br/>✅ Edge cases<br/>✅ Unexpected failures | **Robustness testing**<br/>Find unknown crash scenarios |

### **Run Comprehensive Security Testing**
```bash
# After completing the main setup above, run fuzzing:
npm run fuzz

# Or manually with more control:
cd trident-tests && trident fuzz run fuzz_0
```

### **What Fuzzing Tests:**
- ✅ **100,000+ random input combinations** across both programs
- ✅ **Instruction stability** (programs don't crash under load)
- ✅ **Edge case data values** (extreme amounts, malformed data)
- ✅ **Account permutations** (random account combinations)
- ✅ **Stress testing** (10 parallel threads)

### **What Fuzzing WON'T Catch:**
- ❌ **Logic inversions** (our `!=` instead of `==` bug)
- ❌ **Authorization bypasses** (wrong signer acceptance) 
- ❌ **Business rule violations** (fake security checks)

*💡 **Key Insight:** Our vulnerabilities are "successful failures" - they work perfectly but implement wrong security logic. This is why manual tests caught them but fuzzing didn't.*

**Expected Fuzzing Output:**
```
🚨 Testing unsafe withdraw patterns
🚨 Testing withdraw_no_check - should have no access control  
🔄 Testing mixed safe/unsafe operations
Overall: [###########] 100000/100000 (100%) Parallel fuzzing completed!
```

## 🧹 Cleanup Commands

### **Clean All Build Files**
```bash
npm run clean
# or manually:
./clean.sh
```
*Removes all build artifacts, dependencies, and temporary files*

## 🔧 Validator Management

### **Stop Validator**
```bash
pkill -f solana-test-validator
```

### **Restart Validator**
```bash
pkill -f solana-test-validator && solana-test-validator --reset &
```

### **Check Validator Status**
```bash
# Check if validator process is running
ps aux | grep solana-test-validator

# Test if cluster is responding
solana cluster-version

# Test connection with ping
solana ping

# Check current configuration
solana config get
```

## 🛠️ Available Commands

```bash
npm run test:safe           # Test secure vault implementation
npm run test:vulnerabilities # Run exploit demonstrations  
npm run test:all           # Run both test suites
npm run fuzz              # Run automated vulnerability discovery (100k+ tests)
npm run syncids           # Fix DeclaredProgramIdMismatch errors
npm run clean             # Clean all build/temp files
```

## 📊 Expected Results

### **Safe Program Tests:**
```
✅ vault_safe tests
  ✅ Can initialize a vault
  ✅ Can deposit funds  
  ✅ Owner can withdraw funds
  ✅ Non-owner cannot withdraw funds

  4 passing (3s)
```

### **Vulnerability Tests:**
```
✅ VULNERABILITY 1: Inverted Logic - Anyone EXCEPT owner can withdraw
✅ VULNERABILITY 2: Admin Bypass - Anyone who is NOT fake admin can withdraw  
✅ VULNERABILITY 3: Time-Based Bypass - Vulnerable 99.99% of the time

  3 passing (4s)
```

## 🎯 What You'll See

### **Mocha Test Results (Security Validation):**
- **3 Working Exploits** demonstrating critical access control flaws
- **Real attack scenarios** with actual token theft  
- **Specific vulnerability demonstrations** (inverted logic, admin bypass, time bypass)

### **Fuzzing Results (Robustness Testing):**
- **100,000 successful iterations** proving programs don't crash
- **No panics or failures** under stress testing
- **Stable execution** across all instruction combinations

### **Key Learning:**
- **Manual tests** = Find logic bugs and security flaws ✅
- **Fuzzing** = Find crashes and unexpected edge cases ✅  
- **Both needed** for comprehensive security testing 🛡️

## 🔧 Troubleshooting

### **"Connection refused" Error**
```bash
# The validator isn't running, start it:
pkill -f solana-test-validator && solana-test-validator --reset &

# Wait a few seconds, then test:
sleep 5 && solana cluster-version
```

### **"Port 8899 already in use" Error**
```bash
# Kill existing validator and restart:
pkill -f solana-test-validator
sleep 2
solana-test-validator --reset &
```

### **"DeclaredProgramIdMismatch" Error**
```bash
# Program IDs don't match after fresh deployment:
npm run syncids
anchor build && anchor deploy
npm run test:vulnerabilities
```

## 📖 Full Documentation

See [README.md](./README.md) for complete documentation, security analysis, and educational content.

---
**⚡ Ready to hack? Let's go!** 🛡️

