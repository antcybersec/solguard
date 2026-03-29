use anchor_lang::prelude::*;

#[account]
pub struct UserProfile {
    pub wallet: Pubkey,
    pub guardian_1: Option<Pubkey>,
    pub guardian_2: Option<Pubkey>,
    pub guardian_3: Option<Pubkey>,
    pub discipline_score: u16,
    pub created_at: i64,
    pub last_override_at: i64,
    pub override_count: u32,
    pub bump: u8,
}

impl UserProfile {
    pub const LEN: usize = 8 // discriminator
        + 32 // wallet
        + 1 + 32 // guardian_1
        + 1 + 32 // guardian_2
        + 1 + 32 // guardian_3
        + 2 // discipline_score
        + 8 // created_at
        + 8 // last_override_at
        + 4 // override_count
        + 1; // bump
}
