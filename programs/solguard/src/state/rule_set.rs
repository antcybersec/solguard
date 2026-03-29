use anchor_lang::prelude::*;

#[account]
pub struct RuleSet {
    pub user: Pubkey,
    pub rule_count: u8,
    pub rules: [Rule; 10],
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct Rule {
    pub rule_type: u8,
    pub active: bool,
    pub created_at: i64,
    pub last_modified_at: i64,
    pub params: [u8; 32],
    pub bump: u8,
}

impl RuleSet {
    pub const LEN: usize = 8 // discriminator
        + 32 // user
        + 1 // rule_count
        + 10 * (1 + 1 + 8 + 8 + 32 + 1); // rules
}

// Rule Type Constants
pub const RULE_TYPE_TOKEN_AGE_GATE: u8 = 1;
pub const RULE_TYPE_TRADE_SIZE_COOLDOWN: u8 = 2;
pub const RULE_TYPE_TIME_OF_DAY_BLOCK: u8 = 3;
pub const RULE_TYPE_DAILY_LOSS_LIMIT: u8 = 4;
pub const RULE_TYPE_TOKEN_CONCENTRATION_CAP: u8 = 5;
