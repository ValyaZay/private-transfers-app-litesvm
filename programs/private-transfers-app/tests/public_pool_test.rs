use anchor_lang::prelude::*;
use anchor_litesvm::{AnchorContext, AnchorLiteSVM, AssertionHelpers, EventHelpers, TestHelpers};
use solana_keypair::Keypair;
use solana_signer::Signer;


anchor_lang::declare_program!(private_transfers_app);
use crate::private_transfers_app::events::DepositEvent;

use self::private_transfers_app::client::{accounts, args};
use self::private_transfers_app::accounts::{PublicPool};

const BYTES:&[u8] = include_bytes!("../../../target/deploy/private_transfers_app.so");
const SEEDS_PUBLIC_POOL_VAULT: &[u8] = b"public_pool_vault";
pub const SEEDS_PUBLIC_POOL: &[u8] = b"public_pool";
pub const MIN_DEPOSIT_AMOUNT: u64 = 1_000_000; //0.001 SOL

fn get_pool_pda() -> Pubkey {
    Pubkey::find_program_address(&[SEEDS_PUBLIC_POOL], &self::private_transfers_app::ID).0
}

fn get_public_pool_vault_pda(pool_key: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[SEEDS_PUBLIC_POOL_VAULT, pool_key.as_ref()], &self::private_transfers_app::ID).0
}

fn initialize_public_pool_helper(ctx: &mut AnchorContext, authority: &Keypair) -> Pubkey {
    let pool_pda = get_pool_pda();

    let initialize_inx = ctx
        .program()
        .accounts(accounts::PublicPoolInitialize {
            authority: authority.pubkey(),
            public_pool: pool_pda,
            system_program: anchor_lang::system_program::ID,
        })
        .args(args::PublicPoolInitialize {})
        .instruction()
        .unwrap();

    let result = ctx.execute_instruction(initialize_inx, &[authority]).unwrap();
    result.assert_success();

    ctx.svm.assert_account_exists(&pool_pda);

    pool_pda
}

#[test]
fn test_initialize_public_pool() {
    let mut ctx = AnchorLiteSVM::build_with_program(
        private_transfers_app::ID, BYTES);

    let authority = ctx.svm.create_funded_account(10_000_000_000).unwrap();

    let pool_pda = initialize_public_pool_helper(&mut ctx, &authority);

    let pool: PublicPool = ctx.get_account(&pool_pda).unwrap();
    assert_eq!(pool.authority, authority.pubkey());
    assert_eq!(pool.total_deposits, 0);
}

#[test]
fn test_single_deposit_public_pool() {
    let mut ctx = AnchorLiteSVM::build_with_program(private_transfers_app::ID, BYTES);
    let authority = ctx.svm.create_funded_account(10_000_000_000).unwrap();
    let pool_pda = initialize_public_pool_helper(&mut ctx, &authority);

    let amount_to_deposit = 1_000_000_000;
    let depositor = ctx.svm.create_funded_account(amount_to_deposit * 2).unwrap();
    let depositor_balance_before = ctx.svm.get_balance(&depositor.pubkey()).unwrap();

    // Act
    let deposit_inx = ctx
        .program()
        .accounts(accounts::PublicPoolDeposit {
            depositor: depositor.pubkey(),
            public_pool: pool_pda,
            public_pool_vault: get_public_pool_vault_pda(&pool_pda),
            system_program: anchor_lang::system_program::ID,
        })
        .args(args::PublicPoolDeposit {
            amount: amount_to_deposit
        })
        .instruction()
        .unwrap();

    let result = ctx.execute_instruction(deposit_inx, &[&depositor]).unwrap();

    // Assert
    result.assert_success();
    
    let pool: PublicPool = ctx.get_account(&pool_pda).unwrap();
    assert_eq!(pool.total_deposits, amount_to_deposit);

    let depositor_balance_after = ctx.svm.get_balance(&depositor.pubkey()).unwrap();
    let fee = result.inner().fee;
    assert_eq!(depositor_balance_before, depositor_balance_after + amount_to_deposit + fee);
}

#[test]
fn test_multiple_deposit_public_pool() {
    let mut ctx = AnchorLiteSVM::build_with_program(private_transfers_app::ID, BYTES);
    let authority = ctx.svm.create_funded_account(10_000_000_000).unwrap();
    let pool_pda = initialize_public_pool_helper(&mut ctx, &authority);

    let depositor = ctx.svm.create_funded_account(10_000_000_000).unwrap();
    let depositor_balance_before = ctx.svm.get_balance(&depositor.pubkey()).unwrap();

    // Act
    let mut total_deposited: u64 = 0;
    let mut total_fee: u64 = 0;
    for i in 0..3 {
        let amount_to_deposit:u64 = (50_000_000 + i * 10_000_000).try_into().unwrap(); //0.05 + i * 0.01 sol
        let deposit_inx = ctx
        .program()
        .accounts(accounts::PublicPoolDeposit {
            depositor: depositor.pubkey(),
            public_pool: pool_pda,
            public_pool_vault: get_public_pool_vault_pda(&pool_pda),
            system_program: anchor_lang::system_program::ID,
        })
        .args(args::PublicPoolDeposit {
            amount: amount_to_deposit
        })
        .instruction()
        .unwrap();

        let result = ctx.execute_instruction(deposit_inx, &[&depositor]).unwrap();

        // Assert
        result.assert_success();
        total_deposited += amount_to_deposit;
        
        let fee = result.inner().fee;
        total_fee += fee;
    }
    
    // Assert
    let pool: PublicPool = ctx.get_account(&pool_pda).unwrap();
    assert_eq!(pool.total_deposits, total_deposited);

    let depositor_balance_after = ctx.svm.get_balance(&depositor.pubkey()).unwrap();
    
    assert_eq!(depositor_balance_before, depositor_balance_after + total_deposited + total_fee);
}

#[test]
fn test_single_deposit_public_pool_fails_when_deposit_too_small() {
    let mut ctx = AnchorLiteSVM::build_with_program(private_transfers_app::ID, BYTES);
    let authority = ctx.svm.create_funded_account(10_000_000_000).unwrap();
    let pool_pda = initialize_public_pool_helper(&mut ctx, &authority);

    let amount_to_deposit = MIN_DEPOSIT_AMOUNT / 2;
    let depositor = ctx.svm.create_funded_account(amount_to_deposit * 2).unwrap();

    // Act
    let deposit_inx = ctx
        .program()
        .accounts(accounts::PublicPoolDeposit {
            depositor: depositor.pubkey(),
            public_pool: pool_pda,
            public_pool_vault: get_public_pool_vault_pda(&pool_pda),
            system_program: anchor_lang::system_program::ID,
        })
        .args(args::PublicPoolDeposit {
            amount: amount_to_deposit
        })
        .instruction()
        .unwrap();

    ctx.execute_instruction(deposit_inx, &[&depositor]).unwrap().assert_failure().assert_anchor_error("DepositTooSmall");
    
    
}

#[test]
fn test_single_deposit_public_pool_emits_event() {
    let mut ctx = AnchorLiteSVM::build_with_program(private_transfers_app::ID, BYTES);
    let authority = ctx.svm.create_funded_account(10_000_000_000).unwrap();
    let pool_pda = initialize_public_pool_helper(&mut ctx, &authority);

    let amount_to_deposit = MIN_DEPOSIT_AMOUNT;
    let depositor = ctx.svm.create_funded_account(amount_to_deposit * 2).unwrap();

    // Act
    let deposit_inx = ctx
        .program()
        .accounts(accounts::PublicPoolDeposit {
            depositor: depositor.pubkey(),
            public_pool: pool_pda,
            public_pool_vault: get_public_pool_vault_pda(&pool_pda),
            system_program: anchor_lang::system_program::ID,
        })
        .args(args::PublicPoolDeposit {
            amount: amount_to_deposit
        })
        .instruction()
        .unwrap();

    // Act
    let result = ctx.execute_instruction(deposit_inx, &[&depositor]).unwrap();
    
    // Assert
    result.assert_event_emitted::<DepositEvent>();

    let deposit_event: DepositEvent = result.parse_event().unwrap();
    assert_eq!(deposit_event.depositor, depositor.pubkey());
    assert_eq!(deposit_event.amount, amount_to_deposit);
}