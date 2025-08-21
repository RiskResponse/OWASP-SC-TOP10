use crate::fuzz_accounts::FuzzAccounts;
use crate::types::*;
use borsh::{BorshDeserialize, BorshSerialize};
use trident_fuzz::fuzzing::*;

#[derive(TridentInstruction, Default)]
#[program_id("4jjznnFvfQy2TJTCh5aorZH9DcpVcUrRNj4V6vFCoGZG")]
#[discriminator([220u8, 211u8, 122u8, 99u8, 219u8, 99u8, 61u8, 116u8])]
pub struct InitVaultUnsafeInstruction {
    pub accounts: InitVaultUnsafeInstructionAccounts,
    pub data: InitVaultUnsafeInstructionData,
}

/// Instruction Accounts
#[derive(Debug, Clone, TridentAccounts, Default)]
#[instruction_data(InitVaultUnsafeInstructionData)]
#[storage(FuzzAccounts)]
pub struct InitVaultUnsafeInstructionAccounts {
    #[account(mut, signer)]
    pub vault: TridentAccount,

    pub owner: TridentAccount,

    #[account(mut, signer)]
    pub payer: TridentAccount,

    #[account(address = "11111111111111111111111111111111")]
    pub system_program: TridentAccount,
}

/// Instruction Data
#[derive(Debug, BorshDeserialize, BorshSerialize, Clone, Default)]
pub struct InitVaultUnsafeInstructionData {
    pub owner: TridentPubkey,
}

/// Implementation of instruction setters for fuzzing
///
/// Provides methods to:
/// - Set instruction data during fuzzing
/// - Configure instruction accounts during fuzzing
/// - (Optional) Set remaining accounts during fuzzing
///
/// Docs: https://ackee.xyz/trident/docs/latest/start-fuzzing/writting-fuzz-test/
impl InstructionHooks for InitVaultUnsafeInstruction {
    type IxAccounts = FuzzAccounts;
}
