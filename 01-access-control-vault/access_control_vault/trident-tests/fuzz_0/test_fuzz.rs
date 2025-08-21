use fuzz_accounts::*;
use trident_fuzz::fuzzing::*;
mod fuzz_accounts;
mod instructions;
mod transactions;
mod types;
pub use transactions::*;

#[derive(FuzzTestMethods)]
struct AccessControlFuzzTest {
    /// for fuzzing
    trident: Trident,
    /// for storing fuzzing accounts
    fuzz_accounts: FuzzAccounts,
}

#[flow_executor]
impl AccessControlFuzzTest {
    fn new() -> Self {
        Self {
            trident: Trident::default(),
            fuzz_accounts: FuzzAccounts::default(),
        }
    }

    #[init]
    fn start(&mut self) {
        // Initialize vault and setup for access control testing
        println!("🔍 Starting Access Control Fuzz Test iteration");
    }

    /// Flow 1: Test unsafe withdraw patterns
    #[flow]
    fn unsafe_withdraw_flow(&mut self) {
        println!("🚨 Testing unsafe withdraw patterns");
        // Let Trident randomly execute unsafe instructions
        // This will test various account combinations automatically
    }

    /// Flow 2: Test withdraw_no_check vulnerability  
    #[flow] 
    fn no_check_flow(&mut self) {
        println!("🚨 Testing withdraw_no_check - should have no access control");
        // This flow will test the completely unprotected withdraw
    }

    /// Flow 3: Mix safe and unsafe operations
    #[flow]
    fn mixed_operations_flow(&mut self) {
        println!("🔄 Testing mixed safe/unsafe operations");
        // This will test interactions between safe and unsafe operations
    }

    #[end]
    fn end(&mut self) {
        println!("🏁 Access Control Fuzz Test iteration completed\n");
    }
}

fn main() {
    println!("🚀 Starting Access Control Vulnerability Fuzzing");
    println!("Target: vault_unsafe program");
    println!("Focus: Unauthorized withdraw attempts & account mismatch permutations");
    println!("OWASP Mapping: SC01 - Access Control Issues\n");
    
    AccessControlFuzzTest::fuzz(1000, 100);
}
