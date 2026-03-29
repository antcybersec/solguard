use anchor_lang::prelude::*;

#[account]
pub struct UserState {
    pub user: Pubkey,
    pub last_large_trade_timestamp: i64,
    pub daily_realized_loss_lamports: u64,
    pub daily_loss_reset_day: u32,
    pub cooldown_active: bool,
    pub cooldown_expiry: i64,
    pub kamino_deposit_amount: u64,
    pub kamino_receipt_account: Option<Pubkey>,
    pub vault_deposit_timestamp: i64,
}

impl UserState {
    pub const LEN: usize = 8 // discriminator
        + 32 // user
        + 8 // last_large_trade_timestamp
        + 8 // daily_realized_loss_lamports
        + 4 // daily_loss_reset_day
        + 1 // cooldown_active
        + 8 // cooldown_expiry
        + 8 // kamino_deposit_amount
        + 1 + 32 // kamino_receipt_account
        + 8; // vault_deposit_timestamp
}
