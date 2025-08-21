use crate::fuzz_accounts::FuzzAccounts;
use crate::types::*;
use borsh::{BorshDeserialize, BorshSerialize};
use trident_fuzz::fuzzing::*;

#[derive(TridentInstruction, Default)]
#[program_id("4jjznnFvfQy2TJTCh5aorZH9DcpVcUrRNj4V6vFCoGZG")]
#[discriminator([107u8, 69u8, 179u8, 116u8, 145u8, 88u8, 195u8, 234u8])]
pub struct DepositUnsafeInstruction {
    pub accounts: DepositUnsafeInstructionAccounts,
    pub data: DepositUnsafeInstructionData,
}

/// Instruction Accounts
#[derive(Debug, Clone, TridentAccounts, Default)]
#[instruction_data(DepositUnsafeInstructionData)]
#[storage(FuzzAccounts)]
pub struct DepositUnsafeInstructionAccounts {
    #[account(mut)]
    pub vault: TridentAccount,

    pub owner: TridentAccount,
}

/// Instruction Data
#[derive(Debug, BorshDeserialize, BorshSerialize, Clone, Default)]
pub struct DepositUnsafeInstructionData {
    pub amount: u64,
}

/// Implementation of instruction setters for fuzzing
///
/// Provides methods to:
/// - Set instruction data during fuzzing
/// - Configure instruction accounts during fuzzing
/// - (Optional) Set remaining accounts during fuzzing
///
/// Docs: https://ackee.xyz/trident/docs/latest/start-fuzzing/writting-fuzz-test/
impl InstructionHooks for DepositUnsafeInstruction {
    type IxAccounts = FuzzAccounts;
}
