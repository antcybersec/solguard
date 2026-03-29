use anchor_lang::prelude::*;

#[account]
pub struct OverrideRequest {
    pub user: Pubkey,
    pub rule_type_violated: u8,
    pub override_id: u64,
    pub created_at: i64,
    pub expiry: i64,
    pub status: u8, // 0=pending, 1=approved, 2=denied, 3=expired
    pub guardian_signer: Option<Pubkey>,
    pub original_tx_hash: [u8; 32],
}

impl OverrideRequest {
    pub const LEN: usize = 8 // discriminator
        + 32 // user
        + 1 // rule_type_violated
        + 8 // override_id
        + 8 // created_at
        + 8 // expiry
        + 1 // status
        + 1 + 32 // guardian_signer
        + 32; // original_tx_hash
}
