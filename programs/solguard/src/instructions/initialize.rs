use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
pub struct InitializeUser<'info> {
    #[account(
        init,
        payer = user,
        space = UserProfile::LEN,
        seeds = [b"solguard", b"user", user.key().as_ref()],
        bump
    )]
    pub profile: Account<'info, UserProfile>,
    
    #[account(
        init,
        payer = user,
        space = RuleSet::LEN,
        seeds = [b"solguard", b"ruleset", user.key().as_ref()],
        bump
    )]
    pub rule_set: Account<'info, RuleSet>,

    #[account(
        init,
        payer = user,
        space = UserState::LEN,
        seeds = [b"solguard", b"state", user.key().as_ref()],
        bump
    )]
    pub user_state: Account<'info, UserState>,

    #[account(mut)]
    pub user: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn initialize_user(ctx: Context<InitializeUser>) -> Result<()> {
    let profile = &mut ctx.accounts.profile;
    let rule_set = &mut ctx.accounts.rule_set;
    let user_state = &mut ctx.accounts.user_state;
    
    let current_time = Clock::get()?.unix_timestamp;

    // Initialize Profile
    profile.wallet = ctx.accounts.user.key();
    profile.guardian_1 = None;
    profile.guardian_2 = None;
    profile.guardian_3 = None;
    profile.discipline_score = 500;
    profile.created_at = current_time;
    profile.last_override_at = 0;
    profile.override_count = 0;
    profile.bump = ctx.bumps.profile;

    // Initialize RuleSet
    rule_set.user = ctx.accounts.user.key();
    rule_set.rule_count = 0;
    // Default struct rule initializer... rules are zeroes by default in Anchor 

    // Initialize UserState
    user_state.user = ctx.accounts.user.key();
    user_state.last_large_trade_timestamp = 0;
    user_state.daily_realized_loss_lamports = 0;
    user_state.daily_loss_reset_day = 0;
    user_state.cooldown_active = false;
    user_state.cooldown_expiry = 0;
    user_state.kamino_deposit_amount = 0;
    user_state.kamino_receipt_account = None;
    user_state.vault_deposit_timestamp = 0;

    Ok(())
}
