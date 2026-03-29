use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;
pub mod errors;
pub mod utils;

use instructions::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod solguard {
    use super::*;

    pub fn initialize_user(ctx: Context<InitializeUser>) -> Result<()> {
        initialize::initialize_user(ctx)
    }

    pub fn add_rule(ctx: Context<AddRule>, rule_type: u8, params: [u8; 32]) -> Result<()> {
        rules::add_rule(ctx, rule_type, params)
    }

    pub fn modify_rule(ctx: Context<ModifyRule>, rule_index: u8, new_params: [u8; 32]) -> Result<()> {
        rules::modify_rule(ctx, rule_index, new_params)
    }

    pub fn delete_rule(ctx: Context<DeleteRule>, rule_index: u8) -> Result<()> {
        rules::delete_rule(ctx, rule_index)
    }

    pub fn toggle_rule(ctx: Context<ToggleRule>, rule_index: u8, active: bool) -> Result<()> {
        rules::toggle_rule(ctx, rule_index, active)
    }

    pub fn validate_transaction(ctx: Context<ValidateTx>, tx_data: Vec<u8>) -> Result<()> {
        validate::validate_transaction(ctx, tx_data)
    }

    pub fn request_override(
        ctx: Context<RequestOverride>,
        rule_type_violated: u8,
        tx_hash: [u8; 32],
        expiry_hours: u8,
        override_id: u64
    ) -> Result<()> {
        override_req::request_override(ctx, rule_type_violated, tx_hash, expiry_hours, override_id)
    }

    pub fn guardian_approve(ctx: Context<GuardianAction>) -> Result<()> {
        override_req::guardian_approve(ctx)
    }

    pub fn guardian_deny(ctx: Context<GuardianAction>) -> Result<()> {
        override_req::guardian_deny(ctx)
    }

    pub fn execute_override(ctx: Context<ExecuteOverride>, tx_hash: [u8; 32]) -> Result<()> {
        override_req::execute_override(ctx, tx_hash)
    }

    pub fn deposit_to_vault(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
        vault::deposit_to_vault(ctx, amount)
    }

    pub fn withdraw_from_vault(ctx: Context<VaultAction>) -> Result<()> {
        vault::withdraw_from_vault(ctx)
    }

    pub fn set_guardian(ctx: Context<GuardianManagement>, slot: u8, guardian_pubkey: Pubkey) -> Result<()> {
        guardian::set_guardian(ctx, slot, guardian_pubkey)
    }

    pub fn remove_guardian(ctx: Context<GuardianManagement>, slot: u8) -> Result<()> {
        guardian::remove_guardian(ctx, slot)
    }
}

