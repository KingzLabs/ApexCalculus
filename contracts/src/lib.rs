#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, contracterror, symbol_short,
    token, Address, Env, Symbol,
};

// ── Error type ────────────────────────────────────────────────────────────────

#[contracterror]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    NotInitialized = 1,
    AlreadyInitialized = 2,
    InvalidAmount = 3,
    InsufficientCollateral = 4,
    NoPosition = 5,
    Overflow = 6,
    InvalidRate = 7,
    RepayExceedsDebt = 8,
    WithdrawExceedsCollateral = 9,
}

// ── Storage keys ──────────────────────────────────────────────────────────────

// Instance storage (contract-wide config, short-lived, cheap)
const ADMIN: Symbol = symbol_short!("ADMIN");
const TOKEN: Symbol = symbol_short!("TOKEN");
const GLOB_RATE: Symbol = symbol_short!("GLOB_RT");

// Persistent storage (pool totals, long-lived)
const TOTAL_COL: Symbol = symbol_short!("TOT_COL");
const TOTAL_BOR: Symbol = symbol_short!("TOT_BOR");
const SR_CAP: Symbol = symbol_short!("SR_CAP");
const MZ_CAP: Symbol = symbol_short!("MZ_CAP");
const JR_CAP: Symbol = symbol_short!("JR_CAP");
const SR_BOR: Symbol = symbol_short!("SR_BOR");
const MZ_BOR: Symbol = symbol_short!("MZ_BOR");
const JR_BOR: Symbol = symbol_short!("JR_BOR");

// TTL thresholds (in ledgers; ~5s/ledger on mainnet)
const INSTANCE_BUMP_AMOUNT: u32 = 34_560; // ~2 days
const INSTANCE_LIFETIME_THRESHOLD: u32 = 17_280; // ~1 day
const PERSISTENT_BUMP_AMOUNT: u32 = 518_400; // ~30 days
const PERSISTENT_LIFETIME_THRESHOLD: u32 = 259_200; // ~15 days

// ── Types ─────────────────────────────────────────────────────────────────────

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
    pub risk_weight: u64,
    pub reward_multiplier: u64,
    /// Basis points: 15000 = 150.00%
    pub min_collateral_ratio: u64,
}

/// Per-user, per-tranche position. Stored in persistent storage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VaultPosition {
    pub owner: Address,
    pub collateral_amount: i128,
    pub borrowed_amount: i128,
    pub tranche_tier: TrancheTier,
    pub last_update_ledger: u32,
    pub accumulated_yield: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolMetrics {
    pub total_collateral: i128,
    pub total_borrowed: i128,
    /// Scaled by PRECISION (1_000_000 = 100%)
    pub utilization_rate: i128,
    /// Scaled by PRECISION
    pub health_factor: i128,
    pub global_interest_rate: i128,
}

// ── Constants ─────────────────────────────────────────────────────────────────

const PRECISION: i128 = 1_000_000;
const DEFAULT_RATE: i128 = 50_000; // 5% annual
const SECONDS_PER_YEAR: i128 = 31_536_000;

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct ApexCalculusVault;

#[contractimpl]
impl ApexCalculusVault {
    /// Initialize the vault with an admin and the collateral token address.
    pub fn initialize(env: Env, admin: Address, token: Address) {
        if env.storage().instance().has(&ADMIN) {
            panic!("already initialized");
        }
        admin.require_auth();

        // Instance storage: contract config
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&TOKEN, &token);
        env.storage().instance().set(&GLOB_RATE, &DEFAULT_RATE);

        // Persistent storage: pool totals
        env.storage().persistent().set(&TOTAL_COL, &0_i128);
        env.storage().persistent().set(&TOTAL_BOR, &0_i128);
        env.storage().persistent().set(&SR_CAP, &0_i128);
        env.storage().persistent().set(&MZ_CAP, &0_i128);
        env.storage().persistent().set(&JR_CAP, &0_i128);
        env.storage().persistent().set(&SR_BOR, &0_i128);
        env.storage().persistent().set(&MZ_BOR, &0_i128);
        env.storage().persistent().set(&JR_BOR, &0_i128);

        Self::bump_instance(&env);
    }

    /// Deposit collateral tokens into a specific tranche.
    /// Transfers `amount` tokens from `user` to this contract.
    pub fn deposit(
        env: Env,
        user: Address,
        tranche_tier: TrancheTier,
        amount: i128,
    ) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        Self::bump_instance(&env);

        // Transfer tokens from user to contract
        let token_addr: Address = env.storage().instance().get(&TOKEN).ok_or(Error::NotInitialized)?;
        token::Client::new(&env, &token_addr).transfer(&user, &env.current_contract_address(), &amount);

        let position_key = Self::position_key(&tranche_tier, &user);
        let mut position: VaultPosition = env
            .storage()
            .persistent()
            .get(&position_key)
            .unwrap_or(VaultPosition {
                owner: user.clone(),
                collateral_amount: 0,
                borrowed_amount: 0,
                tranche_tier: tranche_tier.clone(),
                last_update_ledger: env.ledger().sequence(),
                accumulated_yield: 0,
            });

        position.collateral_amount = position
            .collateral_amount
            .checked_add(amount)
            .ok_or(Error::Overflow)?;
        position.last_update_ledger = env.ledger().sequence();

        env.storage().persistent().set(&position_key, &position);
        Self::bump_position(&env, &position_key);

        Self::add_persistent(&env, &TOTAL_COL, amount)?;
        Self::add_persistent(&env, &Self::tranche_cap_key(&tranche_tier), amount)?;

        Ok(())
    }

    /// Withdraw collateral tokens from a tranche position.
    /// Transfers `amount` tokens from this contract back to `user`.
    pub fn withdraw(
        env: Env,
        user: Address,
        tranche_tier: TrancheTier,
        amount: i128,
    ) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        Self::bump_instance(&env);

        let position_key = Self::position_key(&tranche_tier, &user);
        let mut position: VaultPosition = env
            .storage()
            .persistent()
            .get(&position_key)
            .ok_or(Error::NoPosition)?;

        let config = Self::tranche_config(&tranche_tier);
        // After withdrawal, remaining collateral must still cover existing debt
        let remaining_collateral = position
            .collateral_amount
            .checked_sub(amount)
            .ok_or(Error::WithdrawExceedsCollateral)?;

        let required_collateral = position
            .borrowed_amount
            .checked_mul(config.min_collateral_ratio as i128)
            .ok_or(Error::Overflow)?
            / 10_000;

        if remaining_collateral < required_collateral {
            return Err(Error::InsufficientCollateral);
        }

        position.collateral_amount = remaining_collateral;
        position.last_update_ledger = env.ledger().sequence();

        env.storage().persistent().set(&position_key, &position);
        Self::bump_position(&env, &position_key);

        // Transfer tokens from contract back to user
        let token_addr: Address = env.storage().instance().get(&TOKEN).ok_or(Error::NotInitialized)?;
        token::Client::new(&env, &token_addr).transfer(&env.current_contract_address(), &user, &amount);

        Self::sub_persistent(&env, &TOTAL_COL, amount)?;
        Self::sub_persistent(&env, &Self::tranche_cap_key(&tranche_tier), amount)?;

        Ok(())
    }

    /// Borrow against deposited collateral.
    /// Transfers `amount` tokens from this contract to `user`.
    pub fn borrow(
        env: Env,
        user: Address,
        tranche_tier: TrancheTier,
        amount: i128,
    ) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        Self::bump_instance(&env);

        let position_key = Self::position_key(&tranche_tier, &user);
        let mut position: VaultPosition = env
            .storage()
            .persistent()
            .get(&position_key)
            .ok_or(Error::NoPosition)?;

        let config = Self::tranche_config(&tranche_tier);
        let required_collateral = (position.borrowed_amount + amount)
            .checked_mul(config.min_collateral_ratio as i128)
            .ok_or(Error::Overflow)?
            / 10_000;

        if position.collateral_amount < required_collateral {
            return Err(Error::InsufficientCollateral);
        }

        position.borrowed_amount = position
            .borrowed_amount
            .checked_add(amount)
            .ok_or(Error::Overflow)?;
        position.last_update_ledger = env.ledger().sequence();

        env.storage().persistent().set(&position_key, &position);
        Self::bump_position(&env, &position_key);

        // Transfer borrowed tokens from contract to user
        let token_addr: Address = env.storage().instance().get(&TOKEN).ok_or(Error::NotInitialized)?;
        token::Client::new(&env, &token_addr).transfer(&env.current_contract_address(), &user, &amount);

        Self::add_persistent(&env, &TOTAL_BOR, amount)?;
        Self::add_persistent(&env, &Self::tranche_bor_key(&tranche_tier), amount)?;

        Ok(())
    }

    /// Repay borrowed tokens.
    /// Transfers `amount` tokens from `user` back to this contract.
    pub fn repay(
        env: Env,
        user: Address,
        tranche_tier: TrancheTier,
        amount: i128,
    ) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        Self::bump_instance(&env);

        let position_key = Self::position_key(&tranche_tier, &user);
        let mut position: VaultPosition = env
            .storage()
            .persistent()
            .get(&position_key)
            .ok_or(Error::NoPosition)?;

        if amount > position.borrowed_amount {
            return Err(Error::RepayExceedsDebt);
        }

        // Transfer repayment tokens from user to contract
        let token_addr: Address = env.storage().instance().get(&TOKEN).ok_or(Error::NotInitialized)?;
        token::Client::new(&env, &token_addr).transfer(&user, &env.current_contract_address(), &amount);

        position.borrowed_amount = position
            .borrowed_amount
            .checked_sub(amount)
            .ok_or(Error::Overflow)?;
        position.last_update_ledger = env.ledger().sequence();

        env.storage().persistent().set(&position_key, &position);
        Self::bump_position(&env, &position_key);

        Self::sub_persistent(&env, &TOTAL_BOR, amount)?;
        Self::sub_persistent(&env, &Self::tranche_bor_key(&tranche_tier), amount)?;

        Ok(())
    }

    /// Calculate accrued yield using O(1) Taylor-series approximation of e^(rt).
    pub fn calculate_yield(
        env: Env,
        tranche_tier: TrancheTier,
        principal: i128,
        time_elapsed_seconds: u64,
    ) -> Result<i128, Error> {
        if principal <= 0 || time_elapsed_seconds == 0 {
            return Ok(0);
        }
        Self::bump_instance(&env);

        let config = Self::tranche_config(&tranche_tier);
        let base_rate: i128 = env.storage().instance().get(&GLOB_RATE).unwrap_or(DEFAULT_RATE);

        let tier_rate = base_rate
            .checked_mul(config.reward_multiplier as i128)
            .ok_or(Error::Overflow)?
            / 100;

        // rt scaled by PRECISION
        let rt = tier_rate
            .checked_mul(time_elapsed_seconds as i128)
            .ok_or(Error::Overflow)?
            / SECONDS_PER_YEAR;

        // e^rt ≈ 1 + rt + rt²/2 + rt³/6
        let rt2 = rt.checked_mul(rt).ok_or(Error::Overflow)? / PRECISION;
        let rt3 = rt2.checked_mul(rt).ok_or(Error::Overflow)? / PRECISION;

        let growth = PRECISION
            .checked_add(rt).ok_or(Error::Overflow)?
            .checked_add(rt2 / 2).ok_or(Error::Overflow)?
            .checked_add(rt3 / 6).ok_or(Error::Overflow)?;

        Ok(principal
            .checked_mul(growth.checked_sub(PRECISION).ok_or(Error::Overflow)?)
            .ok_or(Error::Overflow)?
            / PRECISION)
    }

    /// Rebalance tranches based on pool utilization. Admin-only.
    pub fn rebalance_tranches(env: Env) -> Result<(), Error> {
        Self::require_admin(&env)?;
        Self::bump_instance(&env);
        let metrics = Self::get_pool_metrics(env.clone());
        if metrics.utilization_rate > 800_000 {
            Self::execute_capital_rotation(&env, &TrancheTier::Junior, &TrancheTier::Senior)?;
        }
        Ok(())
    }

    /// Emergency fallback: admin moves a user's collateral to the emergency vault.
    pub fn emergency_fallback(
        env: Env,
        user: Address,
        tranche_tier: TrancheTier,
    ) -> Result<(), Error> {
        Self::require_admin(&env)?;
        Self::bump_instance(&env);

        let position_key = Self::position_key(&tranche_tier, &user);
        let position: VaultPosition = env
            .storage()
            .persistent()
            .get(&position_key)
            .ok_or(Error::NoPosition)?;

        if position.collateral_amount > 0 {
            let emg_key = symbol_short!("EMG_VAULT");
            let emg: i128 = env.storage().persistent().get(&emg_key).unwrap_or(0);
            env.storage().persistent().set(
                &emg_key,
                &emg.checked_add(position.collateral_amount).ok_or(Error::Overflow)?,
            );
            env.storage().persistent().extend_ttl(&emg_key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);

            Self::sub_persistent(&env, &TOTAL_COL, position.collateral_amount)?;
            env.storage().persistent().remove(&position_key);
        }

        Ok(())
    }

    /// Get current pool-wide metrics.
    pub fn get_pool_metrics(env: Env) -> PoolMetrics {
        Self::bump_instance(&env);
        let total_collateral: i128 = env.storage().persistent().get(&TOTAL_COL).unwrap_or(0);
        let total_borrowed: i128 = env.storage().persistent().get(&TOTAL_BOR).unwrap_or(0);
        let global_interest_rate: i128 = env.storage().instance().get(&GLOB_RATE).unwrap_or(DEFAULT_RATE);

        let utilization_rate = if total_collateral > 0 {
            total_borrowed.checked_mul(PRECISION).unwrap_or(0) / total_collateral
        } else {
            0
        };

        let health_factor = if total_borrowed > 0 {
            total_collateral.checked_mul(PRECISION).unwrap_or(0) / total_borrowed
        } else {
            PRECISION
        };

        PoolMetrics { total_collateral, total_borrowed, utilization_rate, health_factor, global_interest_rate }
    }

    /// Get a user's position in a specific tranche.
    pub fn get_position(env: Env, user: Address, tranche_tier: TrancheTier) -> Option<VaultPosition> {
        Self::bump_instance(&env);
        env.storage().persistent().get(&Self::position_key(&tranche_tier, &user))
    }

    /// Admin: update the global annual interest rate (scaled by PRECISION; max 100%).
    pub fn set_interest_rate(env: Env, new_rate: i128) -> Result<(), Error> {
        Self::require_admin(&env)?;
        if new_rate < 0 || new_rate > PRECISION {
            return Err(Error::InvalidRate);
        }
        env.storage().instance().set(&GLOB_RATE, &new_rate);
        Self::bump_instance(&env);
        Ok(())
    }

    // ── Private helpers ───────────────────────────────────────────────────────

    fn require_admin(env: &Env) -> Result<Address, Error> {
        let admin: Address = env.storage().instance().get(&ADMIN).ok_or(Error::NotInitialized)?;
        admin.require_auth();
        Ok(admin)
    }

    fn bump_instance(env: &Env) {
        env.storage().instance().extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
    }

    fn bump_position(env: &Env, key: &(Symbol, Address)) {
        env.storage().persistent().extend_ttl(key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
    }

    fn add_persistent(env: &Env, key: &Symbol, amount: i128) -> Result<(), Error> {
        let current: i128 = env.storage().persistent().get(key).unwrap_or(0);
        let new_val = current.checked_add(amount).ok_or(Error::Overflow)?;
        env.storage().persistent().set(key, &new_val);
        env.storage().persistent().extend_ttl(key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
        Ok(())
    }

    fn sub_persistent(env: &Env, key: &Symbol, amount: i128) -> Result<(), Error> {
        let current: i128 = env.storage().persistent().get(key).unwrap_or(0);
        let new_val = current.checked_sub(amount).ok_or(Error::Overflow)?;
        env.storage().persistent().set(key, &new_val);
        env.storage().persistent().extend_ttl(key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
        Ok(())
    }

    fn tranche_config(tier: &TrancheTier) -> TrancheConfig {
        match tier {
            TrancheTier::Senior => TrancheConfig {
                tier: TrancheTier::Senior,
                risk_weight: 100,
                reward_multiplier: 100,
                min_collateral_ratio: 15_000,
            },
            TrancheTier::Mezzanine => TrancheConfig {
                tier: TrancheTier::Mezzanine,
                risk_weight: 150,
                reward_multiplier: 150,
                min_collateral_ratio: 12_500,
            },
            TrancheTier::Junior => TrancheConfig {
                tier: TrancheTier::Junior,
                risk_weight: 200,
                reward_multiplier: 200,
                min_collateral_ratio: 11_000,
            },
        }
    }

    fn position_key(tier: &TrancheTier, user: &Address) -> (Symbol, Address) {
        let sym = match tier {
            TrancheTier::Senior => symbol_short!("POS_SR"),
            TrancheTier::Mezzanine => symbol_short!("POS_MZ"),
            TrancheTier::Junior => symbol_short!("POS_JR"),
        };
        (sym, user.clone())
    }

    fn tranche_cap_key(tier: &TrancheTier) -> Symbol {
        match tier {
            TrancheTier::Senior => SR_CAP,
            TrancheTier::Mezzanine => MZ_CAP,
            TrancheTier::Junior => JR_CAP,
        }
    }

    fn tranche_bor_key(tier: &TrancheTier) -> Symbol {
        match tier {
            TrancheTier::Senior => SR_BOR,
            TrancheTier::Mezzanine => MZ_BOR,
            TrancheTier::Junior => JR_BOR,
        }
    }

    fn execute_capital_rotation(env: &Env, from_tier: &TrancheTier, to_tier: &TrancheTier) -> Result<(), Error> {
        let from_key = Self::tranche_cap_key(from_tier);
        let to_key = Self::tranche_cap_key(to_tier);
        let from_amount: i128 = env.storage().persistent().get(&from_key).unwrap_or(0);
        if from_amount == 0 { return Ok(()); }
        let rotation = from_amount / 20;
        if rotation == 0 { return Ok(()); }
        let new_from = from_amount.checked_sub(rotation).ok_or(Error::Overflow)?;
        let to_amount: i128 = env.storage().persistent().get(&to_key).unwrap_or(0);
        let new_to = to_amount.checked_add(rotation).ok_or(Error::Overflow)?;
        env.storage().persistent().set(&from_key, &new_from);
        env.storage().persistent().set(&to_key, &new_to);
        env.storage().persistent().extend_ttl(&from_key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
        env.storage().persistent().extend_ttl(&to_key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);
        Ok(())
    }
}

mod test;
