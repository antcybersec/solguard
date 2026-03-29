use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::SolGuardError;

#[derive(Accounts)]
pub struct AddRule<'info> {
    #[account(
        mut,
        seeds = [b"solguard", b"ruleset", user.key().as_ref()],
        bump,
        has_one = user
    )]
    pub rule_set: Account<'info, RuleSet>,

    #[account(mut)]
    pub user: Signer<'info>,
}

pub fn add_rule(ctx: Context<AddRule>, rule_type: u8, params: [u8; 32]) -> Result<()> {
    let rule_set = &mut ctx.accounts.rule_set;

    require!(rule_set.rule_count < 10, SolGuardError::RuleSetFull);

    let current_time = Clock::get()?.unix_timestamp;

    let new_rule = Rule {
        rule_type,
        active: true,
        created_at: current_time,
        last_modified_at: current_time,
        params,
        bump: 0, // unused for now on rules array
    };

    rule_set.rules[rule_set.rule_count as usize] = new_rule;
    rule_set.rule_count += 1;

    Ok(())
}

#[derive(Accounts)]
pub struct ModifyRule<'info> {
    #[account(
        mut,
        seeds = [b"solguard", b"ruleset", user.key().as_ref()],
        bump,
        has_one = user
    )]
    pub rule_set: Account<'info, RuleSet>,

    #[account(
        mut,
        seeds = [b"solguard", b"user", user.key().as_ref()],
        bump,
    )]
    pub profile: Account<'info, UserProfile>,

    #[account(mut)]
    pub user: Signer<'info>,
}

pub fn modify_rule(ctx: Context<ModifyRule>, rule_index: u8, new_params: [u8; 32]) -> Result<()> {
    let rule_set = &mut ctx.accounts.rule_set;
    let profile = &mut ctx.accounts.profile;

    require!(rule_index < rule_set.rule_count, SolGuardError::Unauthorized); // index out of bounds check
    
    let current_time = Clock::get()?.unix_timestamp;
    let rule = &mut rule_set.rules[rule_index as usize];

    // Penalty if modified within 7 days (7 * 24 * 60 * 60 = 604800 seconds)
    if current_time - rule.created_at < 604800 {
        if profile.discipline_score >= 10 {
            profile.discipline_score -= 10;
        } else {
            profile.discipline_score = 0;
        }
    }

    rule.params = new_params;
    rule.last_modified_at = current_time;

    Ok(())
}

#[derive(Accounts)]
pub struct DeleteRule<'info> {
    #[account(
        mut,
        seeds = [b"solguard", b"ruleset", user.key().as_ref()],
        bump,
        has_one = user
    )]
    pub rule_set: Account<'info, RuleSet>,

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

pub fn delete_rule(ctx: Context<DeleteRule>, rule_index: u8) -> Result<()> {
    let rule_set = &mut ctx.accounts.rule_set;
    let profile = &mut ctx.accounts.profile;

    require!(rule_index < rule_set.rule_count, SolGuardError::Unauthorized);

    // Shift array
    for i in (rule_index as usize)..(rule_set.rule_count as usize - 1) {
        rule_set.rules[i] = rule_set.rules[i + 1];
    }
    
    rule_set.rule_count -= 1;

    if profile.discipline_score >= 50 {
        profile.discipline_score -= 50;
    } else {
        profile.discipline_score = 0;
    }

    Ok(())
}

#[derive(Accounts)]
pub struct ToggleRule<'info> {
    #[account(
        mut,
        seeds = [b"solguard", b"ruleset", user.key().as_ref()],
        bump,
        has_one = user
    )]
    pub rule_set: Account<'info, RuleSet>,

    #[account(mut)]
    pub user: Signer<'info>,
}

pub fn toggle_rule(ctx: Context<ToggleRule>, rule_index: u8, active: bool) -> Result<()> {
    let rule_set = &mut ctx.accounts.rule_set;
    require!(rule_index < rule_set.rule_count, SolGuardError::Unauthorized);

    let rule = &mut rule_set.rules[rule_index as usize];
    rule.active = active;
    rule.last_modified_at = Clock::get()?.unix_timestamp;

    Ok(())
}
