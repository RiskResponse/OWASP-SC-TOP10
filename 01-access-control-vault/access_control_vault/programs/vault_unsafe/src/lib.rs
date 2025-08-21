use anchor_lang::prelude::*;
use std::str::FromStr;

declare_id!("4jjznnFvfQy2TJTCh5aorZH9DcpVcUrRNj4V6vFCoGZG");

#[program]
pub mod vault_unsafe {
    use super::*;

    /// VULNERABLE: Initializes a vault but relies on client-provided owner field
    /// instead of proper PDA derivation with signer constraints
    pub fn init_vault_unsafe(ctx: Context<InitVaultUnsafe>, owner: Pubkey) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        // VULNERABILITY: Owner is set from client input, not from signer
        vault.owner = owner;
        vault.balance = 0;
        Ok(())
    }

    /// VULNERABLE: Deposit function doesn't verify the owner field matches signer
    pub fn deposit_unsafe(ctx: Context<DepositUnsafe>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.balance = vault
            .balance
            .checked_add(amount)
            .ok_or(VaultError::ArithmeticOverflow)?;
        Ok(())
    }

    /// CRITICAL VULNERABILITY: Flawed authorization logic
    pub fn withdraw_unsafe(ctx: Context<WithdrawUnsafe>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        
        // VULNERABILITY 1: Wrong comparison - checks if signer DOESN'T match owner
        // This allows anyone EXCEPT the owner to withdraw!
        require!(vault.owner != ctx.accounts.signer.key(), VaultError::Unauthorized);
        
        vault.balance = vault
            .balance
            .checked_sub(amount)
            .ok_or(VaultError::ArithmeticUnderflow)?;
        Ok(())
    }

    /// VULNERABILITY: Cross-vault attack via weak validation
    pub fn withdraw_cross_vault(ctx: Context<WithdrawCrossVault>, amount: u64, target_owner: Pubkey) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        
        // VULNERABILITY: Only checks if ANY signer provided target_owner pubkey
        // Doesn't verify the signer actually controls target_owner
        require_keys_eq!(target_owner, ctx.accounts.claimed_owner.key(), VaultError::Unauthorized);
        
        vault.balance = vault
            .balance
            .checked_sub(amount)
            .ok_or(VaultError::ArithmeticUnderflow)?;
        Ok(())
    }

    /// VULNERABILITY: Admin bypass - anyone can be "admin" 
    pub fn withdraw_admin_bypass(ctx: Context<WithdrawAdminBypass>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        
        // VULNERABILITY: Hardcoded "admin" check with wrong comparison
        let fake_admin = Pubkey::from_str("11111111111111111111111111111111").unwrap();
        require!(ctx.accounts.admin.key() != fake_admin, VaultError::Unauthorized);
        // Anyone who is NOT the fake admin can withdraw (which is everyone!)
        
        vault.balance = vault
            .balance
            .checked_sub(amount)
            .ok_or(VaultError::ArithmeticUnderflow)?;
        Ok(())
    }

    /// VULNERABILITY: Time-based bypass (always vulnerable)
    pub fn withdraw_time_bypass(ctx: Context<WithdrawTimeBypass>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        
        // VULNERABILITY: Flawed time check - allows withdrawal most of the time
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;
        
        // Only blocks withdrawals for 1 second per day! 
        require!(current_time % 86400 != 0, VaultError::Unauthorized);
        
        vault.balance = vault
            .balance
            .checked_sub(amount)
            .ok_or(VaultError::ArithmeticUnderflow)?;
        Ok(())
    }

    /// ALTERNATIVE VULNERABILITY: Withdraw that completely skips owner verification
    pub fn withdraw_no_check(ctx: Context<WithdrawNoCheck>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        // CRITICAL: No ownership verification at all!
        vault.balance = vault
            .balance
            .checked_sub(amount)
            .ok_or(VaultError::ArithmeticUnderflow)?;
        Ok(())
    }
}

#[account]
pub struct VaultUnsafe {
    pub owner: Pubkey,
    pub balance: u64,
}

/// VULNERABLE: Initialization without proper constraints
#[derive(Accounts)]
#[instruction(owner: Pubkey)]
pub struct InitVaultUnsafe<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + 32 + 8, // discriminator + owner + balance
        // VULNERABILITY: No seeds/bump constraints, allows arbitrary vault creation
    )]
    pub vault: Account<'info, VaultUnsafe>,
    /// VULNERABILITY: owner is not required to be a signer
    /// CHECK: This account is not validated and can be any arbitrary pubkey
    pub owner: UncheckedAccount<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// VULNERABLE: Deposit without owner verification
#[derive(Accounts)]
pub struct DepositUnsafe<'info> {
    #[account(mut)]
    pub vault: Account<'info, VaultUnsafe>,
    /// VULNERABILITY: owner is not required to be a signer
    /// CHECK: This account is not validated
    pub owner: UncheckedAccount<'info>,
}

/// VULNERABLE: Withdraw with flawed authorization logic
#[derive(Accounts)]
pub struct WithdrawUnsafe<'info> {
    #[account(mut)]
    pub vault: Account<'info, VaultUnsafe>,
    /// Signer is required (passes RPC validation) but logic is flawed
    pub signer: Signer<'info>,
}

/// VULNERABLE: Cross-vault attack structure
#[derive(Accounts)]
pub struct WithdrawCrossVault<'info> {
    #[account(mut)]
    pub vault: Account<'info, VaultUnsafe>,
    /// Attacker provides their own signer
    pub attacker: Signer<'info>,
    /// Attacker can pass ANY pubkey here
    /// CHECK: Not validated - attacker can impersonate any owner
    pub claimed_owner: UncheckedAccount<'info>,
}

/// VULNERABLE: Admin bypass structure  
#[derive(Accounts)]
pub struct WithdrawAdminBypass<'info> {
    #[account(mut)]
    pub vault: Account<'info, VaultUnsafe>,
    /// Any signer can claim to be "admin"
    pub admin: Signer<'info>,
}

/// VULNERABLE: Time-based bypass structure
#[derive(Accounts)]
pub struct WithdrawTimeBypass<'info> {
    #[account(mut)]
    pub vault: Account<'info, VaultUnsafe>,
    /// Anyone can call during 99.99% of the time
    pub anyone: Signer<'info>,
}

/// EXTREMELY VULNERABLE: No checks at all
#[derive(Accounts)]
pub struct WithdrawNoCheck<'info> {
    #[account(mut)]
    pub vault: Account<'info, VaultUnsafe>,
    // No owner field at all - anyone can withdraw!
}

#[error_code]
pub enum VaultError {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,
    #[msg("Arithmetic underflow")]
    ArithmeticUnderflow,
}
