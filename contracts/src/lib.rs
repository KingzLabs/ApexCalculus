#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, vec, Address, Bytes, BytesN, Env, Map, String, Vec,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TrancheTier {
    Senior,
    Mezzanine,
    Junior,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrancheConfig {
    pub tier: TrancheTier,
    pub risk_weight: u128,
    pub reward_multiplier: u128,
    pub min_collateral_ratio: u128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VaultPosition {
    pub owner: Address,
    pub collateral_amount: u128,
    pub borrowed_amount: u128,
    pub tranche_tier: TrancheTier,
    pub last_update_timestamp: u64,
    pub accumulated_yield: u128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolMetrics {
    pub total_collateral: u128,
    pub total_borrowed: u128,
    pub utilization_rate: u128,
    pub health_factor: u128,
    pub global_interest_rate: u128,
}

#[contract]
pub struct ApexCalculusVault;

const COLLATERAL_DECIMALS: u128 = 1_000_000;
const INTEREST_RATE_PRECISION: u128 = 1_000_000;
const SECONDS_PER_YEAR: u64 = 31_536_000;

#[contractimpl]
impl ApexCalculusVault {
    // Initialize the vault with tranche configurations
    pub fn initialize(env: Env, admin: Address) {
        env.storage().instance().set(&String::from_str(&env, "admin"), &admin);
        
        // Set default tranche configurations
        let senior_config = TrancheConfig {
            tier: TrancheTier::Senior,
            risk_weight: 100,
            reward_multiplier: 100,
            min_collateral_ratio: 150,
        };
        
        let mezzanine_config = TrancheConfig {
            tier: TrancheTier::Mezzanine,
            risk_weight: 150,
            reward_multiplier: 150,
            min_collateral_ratio: 125,
        };
        
        let junior_config = TrancheConfig {
            tier: TrancheTier::Junior,
            risk_weight: 200,
            reward_multiplier: 200,
            min_collateral_ratio: 110,
        };
        
        env.storage()
            .instance()
            .set(&String::from_str(&env, "senior_config"), &senior_config);
        env.storage()
            .instance()
            .set(&String::from_str(&env, "mezzanine_config"), &mezzanine_config);
        env.storage()
            .instance()
            .set(&String::from_str(&env, "junior_config"), &junior_config);
    }

    // Deposit collateral into a specific tranche
    pub fn deposit(
        env: Env,
        user: Address,
        tranche_tier: TrancheTier,
        amount: u128,
    ) -> Result<(), String> {
        user.require_auth();
        
        // CAP-0082: Checked arithmetic for overflow protection
        let current_amount: u128 = env
            .storage()
            .instance()
            .get(&user)
            .unwrap_or_else(|| 0);
        
        let new_amount = current_amount.checked_add(amount)
            .ok_or_else(|| String::from_str(&env, "Overflow in deposit calculation"))?;
        
        env.storage().instance().set(&user, &new_amount);
        
        // Update pool metrics
        Self::update_pool_metrics(env);
        
        Ok(())
    }

    // Borrow against collateral with tranche-specific rates
    pub fn borrow(
        env: Env,
        user: Address,
        tranche_tier: TrancheTier,
        amount: u128,
    ) -> Result<(), String> {
        user.require_auth();
        
        let collateral: u128 = env.storage().instance().get(&user).unwrap_or(0);
        let config = Self::get_tranche_config(env, tranche_tier.clone());
        
        // Calculate required collateral
        let required_collateral = Self::checked_multiply(
            amount,
            config.min_collateral_ratio,
            &env,
        )? / 100;
        
        if collateral < required_collateral {
            return Err(String::from_str(&env, "Insufficient collateral"));
        }
        
        // CAP-0082: Checked arithmetic for borrow tracking
        let current_borrowed: u128 = env
            .storage()
            .instance()
            .get(&String::from_str(&env, &format!("{:?}_borrowed", tranche_tier)))
            .unwrap_or_else(|| 0);
        
        let new_borrowed = current_borrowed.checked_add(amount)
            .ok_or_else(|| String::from_str(&env, "Overflow in borrow calculation"))?;
        
        env.storage()
            .instance()
            .set(&String::from_str(&env, &format!("{:?}_borrowed", tranche_tier)), &new_borrowed);
        
        Self::update_pool_metrics(env);
        
        Ok(())
    }

    // Calculate compound interest with second-by-second precision
    pub fn calculate_yield(
        env: Env,
        user: Address,
        tranche_tier: TrancheTier,
        principal: u128,
        time_elapsed_seconds: u64,
    ) -> Result<u128, String> {
        let config = Self::get_tranche_config(env, tranche_tier);
        let base_rate = Self::get_global_interest_rate(env);
        
        // CAP-0082: Safe compound interest calculation
        let tier_adjusted_rate = Self::checked_multiply(
            base_rate,
            config.reward_multiplier,
            &env,
        )? / 100;
        
        // Convert to per-second rate
        let per_second_rate = tier_adjusted_rate / INTEREST_RATE_PRECISION / SECONDS_PER_YEAR as u128;
        
        // Compound interest formula: P * (1 + r)^t
        // Using safe arithmetic to prevent overflow
        let yield_amount = Self::safe_compound_calculation(
            principal,
            per_second_rate,
            time_elapsed_seconds,
            &env,
        )?;
        
        Ok(yield_amount)
    }

    // Safe compound calculation with overflow protection
    fn safe_compound_calculation(
        principal: u128,
        rate_per_second: u128,
        seconds: u64,
        env: &Env,
    ) -> Result<u128, String> {
        // For very large time periods, use logarithmic approximation
        if seconds > 1_000_000 {
            return Self::logarithmic_yield_approximation(
                principal,
                rate_per_second,
                seconds,
                env,
            );
        }
        
        // Direct calculation for smaller time periods
        let mut result = principal;
        for _ in 0..seconds {
            let interest = Self::checked_multiply(result, rate_per_second, env)?
                / INTEREST_RATE_PRECISION;
            result = result.checked_add(interest)
                .ok_or_else(|| String::from_str(env, "Overflow in compound calculation"))?;
        }
        
        Ok(result - principal)
    }

    // Logarithmic approximation for large time periods
    fn logarithmic_yield_approximation(
        principal: u128,
        rate_per_second: u128,
        seconds: u64,
        env: &Env,
    ) -> Result<u128, String> {
        // Approximate using continuous compounding: P * e^(rt) - P
        // Using Taylor series expansion for e^x
        let rt = Self::checked_multiply(rate_per_second as u128, seconds as u128, env)?
            / INTEREST_RATE_PRECISION;
        
        // Taylor series: e^x ≈ 1 + x + x²/2! + x³/3! + ...
        let x = rt;
        let x_squared = Self::checked_multiply(x, x, env)? / INTEREST_RATE_PRECISION;
        let x_cubed = Self::checked_multiply(x_squared, x, env)? / INTEREST_RATE_PRECISION;
        
        let e_rt = INTEREST_RATE_PRECISION
            .checked_add(x)
            .ok_or_else(|| String::from_str(env, "Overflow in exponential calculation"))?
            .checked_add(x_squared / 2)
            .ok_or_else(|| String::from_str(env, "Overflow in exponential calculation"))?
            .checked_add(x_cubed / 6)
            .ok_or_else(|| String::from_str(env, "Overflow in exponential calculation"))?;
        
        let final_amount = Self::checked_multiply(principal, e_rt, env)? / INTEREST_RATE_PRECISION;
        
        Ok(final_amount - principal)
    }

    // Rebalance tranches based on pool health
    pub fn rebalance_tranches(env: Env) -> Result<(), String> {
        let metrics = Self::get_pool_metrics(env);
        
        // If utilization rate is too high, trigger rebalancing
        if metrics.utilization_rate > 800_000 {
            // Move capital from junior to senior tranche
            Self::execute_capital_rotation(env, TrancheTier::Junior, TrancheTier::Senior)?;
        }
        
        Ok(())
    }

    // Execute capital rotation between tranches
    fn execute_capital_rotation(
        env: Env,
        from_tier: TrancheTier,
        to_tier: TrancheTier,
    ) -> Result<(), String> {
        let rotation_amount: u128 = env
            .storage()
            .instance()
            .get(&String::from_str(&env, &format!("{:?}_capital", from_tier)))
            .unwrap_or_else(|| 0);
        
        if rotation_amount == 0 {
            return Ok(());
        }
        
        // CAP-0082: Safe transfer between tranches
        let from_amount = env
            .storage()
            .instance()
            .get(&String::from_str(&env, &format!("{:?}_capital", from_tier)))
            .unwrap_or_else(|| 0);
        
        let new_from_amount = from_amount
            .checked_sub(rotation_amount)
            .ok_or_else(|| String::from_str(&env, "Underflow in capital rotation"))?;
        
        let to_amount = env
            .storage()
            .instance()
            .get(&String::from_str(&env, &format!("{:?}_capital", to_tier)))
            .unwrap_or_else(|| 0);
        
        let new_to_amount = to_amount
            .checked_add(rotation_amount)
            .ok_or_else(|| String::from_str(&env, "Overflow in capital rotation"))?;
        
        env.storage()
            .instance()
            .set(&String::from_str(&env, &format!("{:?}_capital", from_tier)), &new_from_amount);
        env.storage()
            .instance()
            .set(&String::from_str(&env, &format!("{:?}_capital", to_tier)), &new_to_amount);
        
        Ok(())
    }

    // Get tranche configuration
    fn get_tranche_config(env: Env, tier: TrancheTier) -> TrancheConfig {
        match tier {
            TrancheTier::Senior => env
                .storage()
                .instance()
                .get(&String::from_str(&env, "senior_config"))
                .unwrap(),
            TrancheTier::Mezzanine => env
                .storage()
                .instance()
                .get(&String::from_str(&env, "mezzanine_config"))
                .unwrap(),
            TrancheTier::Junior => env
                .storage()
                .instance()
                .get(&String::from_str(&env, "junior_config"))
                .unwrap(),
        }
    }

    // Get global interest rate
    fn get_global_interest_rate(env: Env) -> u128 {
        env.storage()
            .instance()
            .get(&String::from_str(&env, "global_interest_rate"))
            .unwrap_or_else(|| 50_000) // 5% default
    }

    // Update pool metrics
    fn update_pool_metrics(env: Env) {
        let total_collateral: u128 = env
            .storage()
            .instance()
            .get(&String::from_str(&env, "total_collateral"))
            .unwrap_or_else(|| 0);
        
        let total_borrowed: u128 = env
            .storage()
            .instance()
            .get(&String::from_str(&env, "total_borrowed"))
            .unwrap_or_else(|| 0);
        
        let utilization_rate = if total_collateral > 0 {
            (total_borrowed * INTEREST_RATE_PRECISION) / total_collateral
        } else {
            0
        };
        
        let health_factor = if total_borrowed > 0 {
            (total_collateral * INTEREST_RATE_PRECISION) / total_borrowed
        } else {
            INTEREST_RATE_PRECISION
        };
        
        let metrics = PoolMetrics {
            total_collateral,
            total_borrowed,
            utilization_rate,
            health_factor,
            global_interest_rate: Self::get_global_interest_rate(env),
        };
        
        env.storage()
            .instance()
            .set(&String::from_str(&env, "pool_metrics"), &metrics);
    }

    // Get pool metrics
    pub fn get_pool_metrics(env: Env) -> PoolMetrics {
        env.storage()
            .instance()
            .get(&String::from_str(&env, "pool_metrics"))
            .unwrap_or_else(|| PoolMetrics {
                total_collateral: 0,
                total_borrowed: 0,
                utilization_rate: 0,
                health_factor: INTEREST_RATE_PRECISION,
                global_interest_rate: 50_000,
            })
    }

    // CAP-0082: Checked multiplication helper
    fn checked_multiply(a: u128, b: u128, env: &Env) -> Result<u128, String> {
        a.checked_mul(b)
            .ok_or_else(|| String::from_str(env, "Multiplication overflow"))
    }

    // Emergency fallback for overflow scenarios
    pub fn emergency_fallback(env: Env, user: Address) -> Result<(), String> {
        // Route to safety loop instead of freezing
        let safety_amount: u128 = env.storage().instance().get(&user).unwrap_or(0);
        
        if safety_amount > 0 {
            // Move to emergency vault
            env.storage()
                .instance()
                .set(&String::from_str(&env, "emergency_vault"), &safety_amount);
            env.storage().instance().set(&user, &0);
        }
        
        Ok(())
    }
}
