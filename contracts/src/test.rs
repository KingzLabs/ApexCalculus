#![cfg(test)]

use apex_calculus_contracts::{ApexCalculusVault, TrancheTier, PoolMetrics};
use soroban_sdk::{Address, Env};

#[test]
fn test_initialize() {
    let env = Env::default();
    let admin = Address::generate(&env);
    
    ApexCalculusVault::initialize(env.clone(), admin);
    
    // Verify initialization
    let stored_admin = env.storage().instance().get(&soroban_sdk::String::from_str(&env, "admin"));
    assert!(stored_admin.is_some());
}

#[test]
fn test_deposit() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    
    ApexCalculusVault::initialize(env.clone(), admin);
    
    let result = ApexCalculusVault::deposit(env.clone(), user.clone(), TrancheTier::Senior, 1000);
    assert!(result.is_ok());
}

#[test]
fn test_checked_arithmetic() {
    let env = Env::default();
    
    // Test safe multiplication
    let result = 100u128.checked_mul(200);
    assert_eq!(result, Some(20000));
    
    // Test overflow detection
    let max = u128::MAX;
    let overflow_result = max.checked_mul(2);
    assert!(overflow_result.is_none());
}

#[test]
fn test_pool_metrics() {
    let env = Env::default();
    let admin = Address::generate(&env);
    
    ApexCalculusVault::initialize(env.clone(), admin);
    
    let metrics = ApexCalculusVault::get_pool_metrics(env);
    assert_eq!(metrics.total_collateral, 0);
    assert_eq!(metrics.total_borrowed, 0);
}
