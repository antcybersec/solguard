use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::SolGuardError;

#[derive(Accounts)]
pub struct GuardianManagement<'info> {
    #[account(
        mut,
        seeds = [b"solguard", b"user", user.key().as_ref()],
        bump,
        has_one = wallet @ SolGuardError::Unauthorized
    )]
    pub profile: Account<'info, UserProfile>,

    #[account(mut)]
    pub user: Signer<'info>,
}

pub fn set_guardian(ctx: Context<GuardianManagement>, slot: u8, guardian_pubkey: Pubkey) -> Result<()> {
    let profile = &mut ctx.accounts.profile;

    match slot {
        1 => profile.guardian_1 = Some(guardian_pubkey),
        2 => profile.guardian_2 = Some(guardian_pubkey),
        3 => profile.guardian_3 = Some(guardian_pubkey),
        _ => return err!(SolGuardError::Unauthorized), // invalid slot
    }

    Ok(())
}

pub fn remove_guardian(ctx: Context<GuardianManagement>, slot: u8) -> Result<()> {
    let profile = &mut ctx.accounts.profile;

    match slot {
        1 => profile.guardian_1 = None,
        2 => profile.guardian_2 = None,
        3 => profile.guardian_3 = None,
        _ => return err!(SolGuardError::Unauthorized), // invalid slot
    }

    Ok(())
}
