use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::SolGuardError;

#[derive(Accounts)]
pub struct VaultAction<'info> {
    #[account(
        mut,
        seeds = [b"solguard", b"state", user.key().as_ref()],
        bump,
        has_one = user
    )]
    pub user_state: Account<'info, UserState>,

    #[account(mut)]
    pub user: Signer<'info>,

    // Note: in a real implementation, you would need the SystemProgram, TokenProgram, 
    // Kamino program ID, and the relevant vault/receipt accounts passed here for CPI.
    // For MVP structure, we define the signature and state updates.
}

pub fn deposit_to_vault(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
    let user_state = &mut ctx.accounts.user_state;
    // MVP Fallback: If no CPI implemented, or CPI fails, funds are moved to a PDA escrow.
    // For now we simulate the state update.
    
    user_state.kamino_deposit_amount += amount;
    user_state.vault_deposit_timestamp = Clock::get()?.unix_timestamp;

    // TODO: CPI to token program to transfer funds, CPI to Kamino to deposit.

    Ok(())
}

pub fn withdraw_from_vault(ctx: Context<VaultAction>) -> Result<()> {
    let user_state = &mut ctx.accounts.user_state;
    let clock = Clock::get()?;

    if user_state.cooldown_active {
        require!(clock.unix_timestamp >= user_state.cooldown_expiry, SolGuardError::VaultCooldownNotExpired);
    }

    // MVP Fallback simulated withdrawal

    user_state.kamino_deposit_amount = 0;
    user_state.vault_deposit_timestamp = 0;
    user_state.cooldown_active = false;

    // TODO: CPI to Kamino to withdraw, CPI to token program to send back funds

    Ok(())
}
