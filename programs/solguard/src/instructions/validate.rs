use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::SolGuardError;

#[derive(Accounts)]
pub struct ValidateTx<'info> {
    #[account(
        seeds = [b"solguard", b"ruleset", user.key().as_ref()],
        bump,
        has_one = user
    )]
    pub rule_set: Account<'info, RuleSet>,

    #[account(
        mut,
        seeds = [b"solguard", b"state", user.key().as_ref()],
        bump,
        has_one = user
    )]
    pub user_state: Account<'info, UserState>,

    pub user: Signer<'info>,
}

pub fn validate_transaction(ctx: Context<ValidateTx>, _tx_data: Vec<u8>) -> Result<()> {
    let rule_set = &ctx.accounts.rule_set;
    let user_state = &mut ctx.accounts.user_state;
    // NOTE: In an actual production environment, you would parse the tx_data here to extract
    // the target contract, token amounts, and other relevant metadata. 
    // You would then evaluate it against each Rule in `rule_set.rules`.
    // For V1 MVP backend handles parsing, but smart contract could still enforce cooling off.

    let clock = Clock::get()?;
    
    // Quick cooldown check for TRADE_SIZE_COOLDOWN
    if user_state.cooldown_active && clock.unix_timestamp < user_state.cooldown_expiry {
        return err!(SolGuardError::CooldownActive);
    }

    Ok(())
}
