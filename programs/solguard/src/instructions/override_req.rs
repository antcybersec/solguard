use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::SolGuardError;

#[derive(Accounts)]
#[instruction(rule_type_violated: u8, tx_hash: [u8; 32], override_id: u64)]
pub struct RequestOverride<'info> {
    #[account(
        init,
        payer = user,
        space = OverrideRequest::LEN,
        seeds = [b"solguard", b"override", user.key().as_ref(), &override_id.to_le_bytes()],
        bump
    )]
    pub override_request: Account<'info, OverrideRequest>,

    #[account(
        mut,
        seeds = [b"solguard", b"user", user.key().as_ref()],
        bump,
        has_one = wallet @ SolGuardError::Unauthorized
    )]
    pub profile: Account<'info, UserProfile>,

    #[account(mut)]
    pub user: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn request_override(
    ctx: Context<RequestOverride>,
    rule_type_violated: u8,
    tx_hash: [u8; 32],
    expiry_hours: u8,
    override_id: u64
) -> Result<()> {
    let override_request = &mut ctx.accounts.override_request;
    let current_time = Clock::get()?.unix_timestamp;

    override_request.user = ctx.accounts.user.key();
    override_request.rule_type_violated = rule_type_violated;
    override_request.override_id = override_id;
    override_request.created_at = current_time;
    override_request.expiry = current_time + (expiry_hours as i64 * 3600);
    override_request.status = 0; // pending
    override_request.guardian_signer = None;
    override_request.original_tx_hash = tx_hash;

    Ok(())
}

#[derive(Accounts)]
pub struct GuardianAction<'info> {
    #[account(mut)]
    pub override_request: Account<'info, OverrideRequest>,

    #[account(
        mut,
        seeds = [b"solguard", b"user", override_request.user.as_ref()],
        bump,
    )]
    pub profile: Account<'info, UserProfile>,

    #[account(mut)]
    pub guardian: Signer<'info>,
}

pub fn guardian_approve(ctx: Context<GuardianAction>) -> Result<()> {
    let override_request = &mut ctx.accounts.override_request;
    let profile = &mut ctx.accounts.profile;
    let guardian_key = ctx.accounts.guardian.key();

    // Check if guardian is one of the 3
    require!(
        Some(guardian_key) == profile.guardian_1 ||
        Some(guardian_key) == profile.guardian_2 ||
        Some(guardian_key) == profile.guardian_3,
        SolGuardError::InvalidGuardian
    );

    let current_time = Clock::get()?.unix_timestamp;
    require!(current_time < override_request.expiry, SolGuardError::OverrideExpired);

    override_request.status = 1; // approved
    override_request.guardian_signer = Some(guardian_key);

    if profile.discipline_score >= 25 {
        profile.discipline_score -= 25;
    } else {
        profile.discipline_score = 0; // Negative penalty
    }

    Ok(())
}

pub fn guardian_deny(ctx: Context<GuardianAction>) -> Result<()> {
    let override_request = &mut ctx.accounts.override_request;
    let profile = &ctx.accounts.profile;
    let guardian_key = ctx.accounts.guardian.key();

    require!(
        Some(guardian_key) == profile.guardian_1 ||
        Some(guardian_key) == profile.guardian_2 ||
        Some(guardian_key) == profile.guardian_3,
        SolGuardError::InvalidGuardian
    );

    let current_time = Clock::get()?.unix_timestamp;
    require!(current_time < override_request.expiry, SolGuardError::OverrideExpired);

    override_request.status = 2; // denied
    override_request.guardian_signer = Some(guardian_key);

    Ok(())
}

#[derive(Accounts)]
pub struct ExecuteOverride<'info> {
    #[account(mut)]
    pub override_request: Account<'info, OverrideRequest>,

    pub user: Signer<'info>,
}

pub fn execute_override(ctx: Context<ExecuteOverride>, tx_hash: [u8; 32]) -> Result<()> {
    let override_request = &ctx.accounts.override_request;

    require!(override_request.user == ctx.accounts.user.key(), SolGuardError::Unauthorized);
    require!(override_request.status == 1, SolGuardError::Unauthorized); // 1 = approved
    require!(override_request.original_tx_hash == tx_hash, SolGuardError::TxHashMismatch);

    let current_time = Clock::get()?.unix_timestamp;
    require!(current_time < override_request.expiry, SolGuardError::OverrideExpired);

    Ok(())
}
