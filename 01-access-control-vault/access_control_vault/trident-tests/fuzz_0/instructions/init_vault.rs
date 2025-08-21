use crate::fuzz_accounts::FuzzAccounts;
use crate::types::*;
use borsh::{BorshDeserialize, BorshSerialize};
use trident_fuzz::fuzzing::*;

#[derive(TridentInstruction, Default)]
#[program_id("3NCg22pApeWqLQBHrEeQa1JNiQ8HVXuh99LytfeJYyZa")]
#[discriminator([77u8, 79u8, 85u8, 150u8, 33u8, 217u8, 52u8, 106u8])]
pub struct InitVaultInstruction {
    pub accounts: InitVaultInstructionAccounts,
    pub data: InitVaultInstructionData,
}

/// Instruction Accounts
#[derive(Debug, Clone, TridentAccounts, Default)]
#[instruction_data(InitVaultInstructionData)]
#[storage(FuzzAccounts)]
pub struct InitVaultInstructionAccounts {
    #[account(mut)]
    pub vault: TridentAccount,

    #[account(signer)]
    pub owner: TridentAccount,

    #[account(mut, signer)]
    pub payer: TridentAccount,

    #[account(address = "11111111111111111111111111111111")]
    pub system_program: TridentAccount,
}

/// Instruction Data
#[derive(Debug, BorshDeserialize, BorshSerialize, Clone, Default)]
pub struct InitVaultInstructionData {}

/// Implementation of instruction setters for fuzzing
///
/// Provides methods to:
/// - Set instruction data during fuzzing
/// - Configure instruction accounts during fuzzing
/// - (Optional) Set remaining accounts during fuzzing
///
/// Docs: https://ackee.xyz/trident/docs/latest/start-fuzzing/writting-fuzz-test/
impl InstructionHooks for InitVaultInstruction {
    type IxAccounts = FuzzAccounts;
}
