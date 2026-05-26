use anchor_lang::prelude::*;
use anchor_lang::system_program;

pub mod state;
pub mod events;
pub mod errors;
pub mod constants;

pub use state::*;
pub use events::*;
pub use errors::PrivateTransfersError;
pub use constants::*;

declare_id!("HPLNfAMZjSUYWVd8M6AHHdDnYnWGcc2xkv8XNj3qF5Fo");

#[program]
pub mod private_transfers_app {

use super::*;

    pub fn public_pool_initialize(ctx: Context<PublicPoolInitialize>) -> Result<()> {
        let public_pool = &mut ctx.accounts.public_pool;
        public_pool.set_inner(PublicPool {
            authority: ctx.accounts.authority.key(),
            total_deposits: 0,
        });

        msg!("Public Pool initialized");

        Ok(())
    }

    pub fn public_pool_deposit(ctx: Context<PublicPoolDeposit>, amount: u64,) -> Result<()> {
        let public_pool = &mut ctx.accounts.public_pool;
        require!(amount >= MIN_DEPOSIT_AMOUNT, PrivateTransfersError::DepositTooSmall);

        let cpi_context = CpiContext::new(
            ctx.accounts.system_program.key(),
            system_program::Transfer {
                from:ctx.accounts.depositor.to_account_info(),
                to: ctx.accounts.public_pool_vault.to_account_info(),
            },
        );
        system_program::transfer(cpi_context, amount)?;

        emit!(DepositEvent {
            depositor: ctx.accounts.depositor.key(),
            amount: amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        public_pool.total_deposits += amount;

        msg!("Public deposit: {} lamports from {}", amount, ctx.accounts.depositor.key());

        Ok(())
    }

    pub fn public_pool_withdraw(ctx: Context<PublicPoolWithdraw>, recipient: Pubkey, amount: u64,) -> Result<()> {
        require!(ctx.accounts.recipient.key() == recipient, PrivateTransfersError::RecipientMismatch);
        require!(ctx.accounts.public_pool_vault.lamports() >= amount, PrivateTransfersError::InsufficientVaultBalance);

        let public_pool_key = ctx.accounts.public_pool.key();
        let signer_seeds: &[&[&[u8]]] = &[&[SEEDS_PUBLIC_POOL_VAULT, public_pool_key.as_ref(), &[ctx.bumps.public_pool_vault]]];

        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.system_program.key(),
            system_program::Transfer {
                from: ctx.accounts.public_pool_vault.to_account_info(),
                to: ctx.accounts.recipient.to_account_info(),
            }, 
            signer_seeds);

        system_program::transfer(cpi_context, amount)?;

        emit!(WithdrawEvent {
            recipient: recipient,
            amount: amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        msg!("Public withdrawal: {} lamports to {}", amount, recipient);

        Ok(())
    }
}

#[derive(Accounts)]
pub struct PublicPoolInitialize<'info>{
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = PublicPool::DISCRIMINATOR.len() + PublicPool::INIT_SPACE,
        seeds = [SEEDS_PUBLIC_POOL],
        bump,
    )]
    pub public_pool: Account<'info, PublicPool>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PublicPoolDeposit<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,

    #[account(
        mut,
        seeds = [SEEDS_PUBLIC_POOL],
        bump,
    )]
    pub public_pool: Account<'info, PublicPool>,

    #[account(
        mut,
        seeds = [SEEDS_PUBLIC_POOL_VAULT, public_pool.key().as_ref()], 
        bump
    )]
    pub public_pool_vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PublicPoolWithdraw<'info> {
    #[account(
        seeds = [SEEDS_PUBLIC_POOL],
        bump,
    )]
    pub public_pool: Account<'info, PublicPool>,

    #[account(
        mut,
        seeds = [SEEDS_PUBLIC_POOL_VAULT, public_pool.key().as_ref()], 
        bump
    )]
    pub public_pool_vault: SystemAccount<'info>,

    /// CHECK: Validated in instruction logic
    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}
