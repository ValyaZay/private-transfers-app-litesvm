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

declare_id!("13MBsFPCbvq1WQjrfvU5weGoHpv5zxd9HqNKNwDKDAiw");

#[program]
pub mod private_transfers_app {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        pool.set_inner(Pool {
            authority: ctx.accounts.authority.key(),
            total_deposits: 0,
        });

        msg!("Pool initialized");

        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64,) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        require!(amount >= MIN_DEPOSIT_AMOUNT, PrivateTransfersError::DepositTooSmall);

        let cpi_context = CpiContext::new(
            ctx.accounts.system_program.key(),
            system_program::Transfer {
                from:ctx.accounts.depositor.to_account_info(),
                to: ctx.accounts.pool_vault.to_account_info(),
            },
        );
        system_program::transfer(cpi_context, amount)?;

        emit!(DepositEvent {
            depositor: ctx.accounts.depositor.key(),
            amount: amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        pool.total_deposits += 1;

        msg!("Public deposit: {} lamports from {}", amount, ctx.accounts.depositor.key());

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info>{
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = Pool::DISCRIMINATOR.len() + Pool::INIT_SPACE,
        seeds = [b"pool"],
        bump,
    )]
    pub pool: Account<'info, Pool>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,

    #[account(
        mut,
        seeds = [b"pool"],
        bump,
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        seeds = [b"vault", pool.key().as_ref()], 
        bump
    )]
    pub pool_vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,

}
