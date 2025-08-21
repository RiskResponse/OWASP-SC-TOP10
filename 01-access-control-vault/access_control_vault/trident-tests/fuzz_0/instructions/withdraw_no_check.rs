use crate::fuzz_accounts::FuzzAccounts;
use crate::types::*;
use borsh::{BorshDeserialize, BorshSerialize};
use trident_fuzz::fuzzing::*;

#[derive(TridentInstruction, Default)]
#[program_id("4jjznnFvfQy2TJTCh5aorZH9DcpVcUrRNj4V6vFCoGZG")]
#[discriminator([206u8, 22u8, 90u8, 79u8, 7u8, 133u8, 128u8, 123u8])]
pub struct WithdrawNoCheckInstruction {
    pub accounts: WithdrawNoCheckInstructionAccounts,
    pub data: WithdrawNoCheckInstructionData,
}

/// Instruction Accounts
#[derive(Debug, Clone, TridentAccounts, Default)]
#[instruction_data(WithdrawNoCheckInstructionData)]
#[storage(FuzzAccounts)]
pub struct WithdrawNoCheckInstructionAccounts {
    #[account(mut)]
    pub vault: TridentAccount,
}

/// Instruction Data
#[derive(Debug, BorshDeserialize, BorshSerialize, Clone, Default)]
pub struct WithdrawNoCheckInstructionData {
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
impl InstructionHooks for WithdrawNoCheckInstruction {
    type IxAccounts = FuzzAccounts;
}
