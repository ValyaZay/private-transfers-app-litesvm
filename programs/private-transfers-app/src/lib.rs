use anchor_lang::prelude::*;

pub mod state;
pub mod events;
pub mod errors;

pub use state::*;
pub use events::*;
pub use errors::PrivateTransfersError;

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

    #[account(
        seeds = [b"vault", pool.key().as_ref()], 
        bump
    )]
    pub pool_vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}
