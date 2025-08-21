use crate::fuzz_accounts::FuzzAccounts;
use crate::types::*;
use borsh::{BorshDeserialize, BorshSerialize};
use trident_fuzz::fuzzing::*;

#[derive(TridentInstruction, Default)]
#[program_id("4jjznnFvfQy2TJTCh5aorZH9DcpVcUrRNj4V6vFCoGZG")]
#[discriminator([181u8, 177u8, 3u8, 29u8, 87u8, 205u8, 89u8, 236u8])]
pub struct WithdrawUnsafeInstruction {
    pub accounts: WithdrawUnsafeInstructionAccounts,
    pub data: WithdrawUnsafeInstructionData,
}

/// Instruction Accounts
#[derive(Debug, Clone, TridentAccounts, Default)]
#[instruction_data(WithdrawUnsafeInstructionData)]
#[storage(FuzzAccounts)]
pub struct WithdrawUnsafeInstructionAccounts {
    #[account(mut)]
    pub vault: TridentAccount,

    pub owner: TridentAccount,
}

/// Instruction Data
#[derive(Debug, BorshDeserialize, BorshSerialize, Clone, Default)]
pub struct WithdrawUnsafeInstructionData {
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
impl InstructionHooks for WithdrawUnsafeInstruction {
    type IxAccounts = FuzzAccounts;
}
