use crate::fuzz_accounts::FuzzAccounts;
use crate::types::*;
use borsh::{BorshDeserialize, BorshSerialize};
use trident_fuzz::fuzzing::*;

#[derive(TridentInstruction, Default)]
#[program_id("3NCg22pApeWqLQBHrEeQa1JNiQ8HVXuh99LytfeJYyZa")]
#[discriminator([183u8, 18u8, 70u8, 156u8, 148u8, 109u8, 161u8, 34u8])]
pub struct WithdrawInstruction {
    pub accounts: WithdrawInstructionAccounts,
    pub data: WithdrawInstructionData,
}

/// Instruction Accounts
#[derive(Debug, Clone, TridentAccounts, Default)]
#[instruction_data(WithdrawInstructionData)]
#[storage(FuzzAccounts)]
pub struct WithdrawInstructionAccounts {
    #[account(mut)]
    pub vault: TridentAccount,

    #[account(signer)]
    pub owner: TridentAccount,
}

/// Instruction Data
#[derive(Debug, BorshDeserialize, BorshSerialize, Clone, Default)]
pub struct WithdrawInstructionData {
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
impl InstructionHooks for WithdrawInstruction {
    type IxAccounts = FuzzAccounts;
}
