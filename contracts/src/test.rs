#![cfg(test)]

use crate::{ApexCalculusVault, TrancheTier};
use soroban_sdk::{
    testutils::Address as _,
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

fn setup() -> (Env, Address, Address, crate::ApexCalculusVaultClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();

    // Deploy a test token (SAC-compatible)
    let token_admin = Address::generate(&env);
    let token_id = env.register_stellar_asset_contract_v2(token_admin.clone()).address();
    let token_admin_client = StellarAssetClient::new(&env, &token_id);

    let contract_id = env.register(ApexCalculusVault, ());
    let client = crate::ApexCalculusVaultClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin, &token_id);

    // Mint tokens to the contract so it can fund borrows
    token_admin_client.mint(&contract_id, &100_000_000);

    (env, admin, token_id, client)
}

#[test]
fn test_initialize() {
    let (_env, _admin, _token, client) = setup();
    let m = client.get_pool_metrics();
    assert_eq!(m.total_collateral, 0);
    assert_eq!(m.total_borrowed, 0);
    assert_eq!(m.global_interest_rate, 50_000);
}

#[test]
#[should_panic(expected = "already initialized")]
fn test_double_initialize_panics() {
    let (env, _admin, token, client) = setup();
    let other = Address::generate(&env);
    client.initialize(&other, &token);
}

#[test]
fn test_deposit_transfers_tokens_and_updates_position() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &1_500_000);

    client.deposit(&user, &TrancheTier::Senior, &1_500_000);

    let pos = client.get_position(&user, &TrancheTier::Senior).unwrap();
    assert_eq!(pos.collateral_amount, 1_500_000);

    let m = client.get_pool_metrics();
    assert_eq!(m.total_collateral, 1_500_000);

    // User's token balance should be 0 after deposit
    assert_eq!(TokenClient::new(&env, &token_id).balance(&user), 0);
}

#[test]
fn test_withdraw_returns_tokens_to_user() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &1_500_000);

    client.deposit(&user, &TrancheTier::Senior, &1_500_000);
    client.withdraw(&user, &TrancheTier::Senior, &500_000);

    let pos = client.get_position(&user, &TrancheTier::Senior).unwrap();
    assert_eq!(pos.collateral_amount, 1_000_000);

    // User should have received 500_000 tokens back
    assert_eq!(TokenClient::new(&env, &token_id).balance(&user), 500_000);

    let m = client.get_pool_metrics();
    assert_eq!(m.total_collateral, 1_000_000);
}

#[test]
fn test_withdraw_blocked_when_undercollateralized() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &1_500_000);

    client.deposit(&user, &TrancheTier::Senior, &1_500_000);
    client.borrow(&user, &TrancheTier::Senior, &1_000_000);

    // Withdrawing 1_000_000 would leave only 500_000 collateral for 1_000_000 debt (need 1_500_000)
    assert!(client.try_withdraw(&user, &TrancheTier::Senior, &1_000_000).is_err());
}

#[test]
fn test_borrow_transfers_tokens_to_user() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &1_500_000);

    client.deposit(&user, &TrancheTier::Senior, &1_500_000);
    client.borrow(&user, &TrancheTier::Senior, &1_000_000);

    let pos = client.get_position(&user, &TrancheTier::Senior).unwrap();
    assert_eq!(pos.borrowed_amount, 1_000_000);

    // User should have received 1_000_000 borrowed tokens
    assert_eq!(TokenClient::new(&env, &token_id).balance(&user), 1_000_000);

    let m = client.get_pool_metrics();
    assert_eq!(m.total_borrowed, 1_000_000);
}

#[test]
fn test_borrow_exceeding_collateral_fails() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &1_000_000);

    client.deposit(&user, &TrancheTier::Senior, &1_000_000);
    // 1_000_000 collateral at 150% supports only ~666_666 borrow
    assert!(client.try_borrow(&user, &TrancheTier::Senior, &1_000_000).is_err());
}

#[test]
fn test_repay_reduces_debt_and_transfers_tokens() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &1_500_000);

    client.deposit(&user, &TrancheTier::Senior, &1_500_000);
    client.borrow(&user, &TrancheTier::Senior, &1_000_000);

    // Give user extra tokens to repay (they spent 1_500_000 on deposit, got 1_000_000 back)
    StellarAssetClient::new(&env, &token_id).mint(&user, &500_000);
    client.repay(&user, &TrancheTier::Senior, &500_000);

    let pos = client.get_position(&user, &TrancheTier::Senior).unwrap();
    assert_eq!(pos.borrowed_amount, 500_000);

    let m = client.get_pool_metrics();
    assert_eq!(m.total_borrowed, 500_000);
}

#[test]
fn test_repay_exceeds_debt_fails() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &3_000_000);

    client.deposit(&user, &TrancheTier::Senior, &1_500_000);
    client.borrow(&user, &TrancheTier::Senior, &1_000_000);

    assert!(client.try_repay(&user, &TrancheTier::Senior, &1_500_000).is_err());
}

#[test]
fn test_full_cycle_deposit_borrow_repay_withdraw() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &2_000_000);

    client.deposit(&user, &TrancheTier::Junior, &1_100_000);
    client.borrow(&user, &TrancheTier::Junior, &1_000_000);

    // Repay full debt
    StellarAssetClient::new(&env, &token_id).mint(&user, &0); // user already has 1_000_000 from borrow
    client.repay(&user, &TrancheTier::Junior, &1_000_000);

    // Withdraw all collateral
    client.withdraw(&user, &TrancheTier::Junior, &1_100_000);

    let pos = client.get_position(&user, &TrancheTier::Junior).unwrap();
    assert_eq!(pos.collateral_amount, 0);
    assert_eq!(pos.borrowed_amount, 0);

    let m = client.get_pool_metrics();
    assert_eq!(m.total_collateral, 0);
    assert_eq!(m.total_borrowed, 0);
}

#[test]
fn test_pool_metrics_utilization_and_health() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &2_000_000);

    client.deposit(&user, &TrancheTier::Senior, &2_000_000);
    client.borrow(&user, &TrancheTier::Senior, &1_000_000);

    let m = client.get_pool_metrics();
    assert_eq!(m.utilization_rate, 500_000); // 50%
    assert_eq!(m.health_factor, 2_000_000);  // 2.0x
}

#[test]
fn test_calculate_yield_senior_one_year() {
    let (_env, _admin, _token, client) = setup();
    let y = client.calculate_yield(&TrancheTier::Senior, &1_000_000, &31_536_000);
    assert!(y >= 49_000 && y <= 52_000, "yield={y}");
}

#[test]
fn test_calculate_yield_junior_higher_multiplier() {
    let (_env, _admin, _token, client) = setup();
    let y = client.calculate_yield(&TrancheTier::Junior, &1_000_000, &31_536_000);
    assert!(y >= 99_000 && y <= 106_000, "yield={y}");
}

#[test]
fn test_set_interest_rate() {
    let (_env, _admin, _token, client) = setup();
    client.set_interest_rate(&100_000);
    assert_eq!(client.get_pool_metrics().global_interest_rate, 100_000);
}

#[test]
fn test_set_interest_rate_out_of_range_fails() {
    let (_env, _admin, _token, client) = setup();
    assert!(client.try_set_interest_rate(&1_100_000).is_err());
}

#[test]
fn test_emergency_fallback_removes_position() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &1_000_000);

    client.deposit(&user, &TrancheTier::Senior, &1_000_000);
    client.emergency_fallback(&user, &TrancheTier::Senior);

    assert!(client.get_position(&user, &TrancheTier::Senior).is_none());
    assert_eq!(client.get_pool_metrics().total_collateral, 0);
}

#[test]
fn test_rebalance_does_not_panic() {
    let (env, _admin, token_id, client) = setup();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user, &1_000_000);

    client.deposit(&user, &TrancheTier::Junior, &1_000_000);
    client.borrow(&user, &TrancheTier::Junior, &900_000);

    let user2 = Address::generate(&env);
    StellarAssetClient::new(&env, &token_id).mint(&user2, &500_000);
    client.deposit(&user2, &TrancheTier::Senior, &500_000);

    client.rebalance_tranches();
}

#[test]
fn test_checked_arithmetic_overflow_protection() {
    assert!(i128::MAX.checked_add(1).is_none());
    assert!(i128::MAX.checked_mul(2).is_none());
    assert_eq!(100_i128.checked_mul(200), Some(20_000));
}
