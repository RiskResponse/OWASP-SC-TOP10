use anchor_lang::prelude::*;

declare_id!("3NCg22pApeWqLQBHrEeQa1JNiQ8HVXuh99LytfeJYyZa");

#[program]
pub mod vault_safe {
use super::*;

pub fn init_vault(ctx: Context<InitVault>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.owner = ctx.accounts.owner.key();
    vault.bump = ctx.bumps.vault;
    vault.balance = 0;
    Ok(())
}

pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.balance = vault
        .balance
        .checked_add(amount)
        .ok_or(VaultError::ArithmeticOverflow)?;
    Ok(())
}

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    require_keys_eq!(vault.owner, ctx.accounts.owner.key(), VaultError::Unauthorized);
    vault.balance = vault
        .balance
        .checked_sub(amount)
        .ok_or(VaultError::ArithmeticUnderflow)?;
    Ok(())
}
}

#[account]
pub struct Vault {
pub owner: Pubkey,
pub balance: u64,
pub bump: u8,
}

#[derive(Accounts)]
pub struct InitVault<'info> {
#[account(
init,
payer = payer,
space = 8 + 32 + 8 + 1,
seeds = [b"vault", owner.key().as_ref()],
bump
)]
pub vault: Account<'info, Vault>,
pub owner: Signer<'info>,
#[account(mut)]
pub payer: Signer<'info>,
pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
#[account(
mut,
seeds = [b"vault", owner.key().as_ref()],
bump = vault.bump,
has_one = owner
)]
pub vault: Account<'info, Vault>,
pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
#[account(
mut,
seeds = [b"vault", owner.key().as_ref()],
bump = vault.bump,
has_one = owner
)]
pub vault: Account<'info, Vault>,
pub owner: Signer<'info>,
}

#[error_code]
pub enum VaultError {
#[msg("Unauthorized")]
Unauthorized,
#[msg("Arithmetic overflow")]
ArithmeticOverflow,
#[msg("Arithmetic underflow")]
ArithmeticUnderflow,
#[msg("Bump not found")]
BumpMissing,
}