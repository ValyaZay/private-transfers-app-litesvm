use anchor_lang::prelude::*;

#[account(discriminator = 1)]
#[derive(InitSpace)]
pub struct PublicPool {
    pub authority: Pubkey,
    pub total_deposits: u64,
}