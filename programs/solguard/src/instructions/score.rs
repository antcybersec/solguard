use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::SolGuardError;

#[derive(Accounts)]
pub struct UpdateScore<'info> {
    #[account(
        mut,
        seeds = [b"solguard", b"user", user.key().as_ref()],
        bump,
        has_one = wallet @ SolGuardError::Unauthorized
    )]
    pub profile: Account<'info, UserProfile>,

    pub user: Signer<'info>, // Internal instruction requires authority? Or system program PDA check?
}

// In a real application, update_discipline_score might be fully internal and not callable
// externally without a proof/CPI, or it would only be invoked by other smart contract instructions.
// Anchor allows internal helper functions, but if this needs to be an instruction, we must guard it.
// The PRD says "Internal instruction... Not callable externally."
// Thus, we keep it as a public rust function, NOT an Anchor instruction endpoint.

pub fn update_discipline_score_internal(profile: &mut Account<UserProfile>, delta: i16) {
    if delta > 0 {
        profile.discipline_score = profile.discipline_score.saturating_add(delta as u16);
    } else {
        let abs_delta = delta.abs() as u16;
        if profile.discipline_score >= abs_delta {
            profile.discipline_score -= abs_delta;
        } else {
            profile.discipline_score = 0;
        }
    }
}
