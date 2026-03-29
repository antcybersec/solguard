use anchor_lang::prelude::*;

#[error_code]
pub enum SolGuardError {
    #[msg("Token mint is too recent for your rules.")]
    TokenTooNew,
    #[msg("Cooling-off period is active.")]
    CooldownActive,
    #[msg("Trading is blocked during this time window per your rules.")]
    BlockedTimeWindow,
    #[msg("Daily loss limit reached. Come back tomorrow.")]
    DailyLossLimitReached,
    #[msg("This trade would exceed your token concentration limit.")]
    ConcentrationExceeded,
    #[msg("Maximum of 10 rules already set.")]
    RuleSetFull,
    #[msg("Signer is not a designated guardian for this user.")]
    InvalidGuardian,
    #[msg("Override request has expired.")]
    OverrideExpired,
    #[msg("Re-submitted transaction hash does not match approved override.")]
    TxHashMismatch,
    #[msg("Attempted vault withdrawal before cooldown period ended.")]
    VaultCooldownNotExpired,
    #[msg("Instruction called by non-owner wallet.")]
    Unauthorized,
}
