//! Tycoon Boost System Contract
//!
//! This contract manages boost tokens, multipliers, and boost calculations
//! for the Tycoon game ecosystem.
//!
//! Multipliers are expressed in basis points: `10000` is 1.0x.
//! - `Multiplicative` boosts are applied in sequence to the base total.
//! - `Additive` boosts are summed and applied as a single factor after the
//!   multiplicative chain.
//! - A boost with `expires_at_ledger == 0` never expires. Otherwise it is
//!   active while `ledger.sequence() < expires_at_ledger`.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[cfg(test)]
mod simulation_scenarios;

#[cfg(test)]
mod test;

/// Base multiplier in basis points (1.0x).
pub const BASE_BPS: u32 = 10_000;

/// Maximum number of simultaneously active boosts per player.
pub const MAX_BOOSTS_PER_PLAYER: u32 = 10;

/// Persistent and instance entries are extended to this many ledgers once
/// their remaining lifetime drops below `TTL_THRESHOLD`.
const TTL_THRESHOLD: u32 = 1_000;
const TTL_EXTEND_TO: u32 = 10_000;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoostType {
    Additive,
    Multiplicative,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Boost {
    pub id: u128,
    pub boost_type: BoostType,
    /// Basis points: for `Additive`, 2000 means +20%; for `Multiplicative`,
    /// 15000 means 1.5x.
    pub value: u32,
    /// Reserved for ordering; not used by `calculate_total_boost`.
    pub priority: u32,
    /// `0` means the boost never expires.
    pub expires_at_ledger: u32,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Boosts(Address),
}

#[contract]
pub struct TycoonBoostSystem;

#[contractimpl]
impl TycoonBoostSystem {
    /// Set the admin. Can only be called once.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("AlreadyInitialized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    }

    /// Return the admin address.
    pub fn admin(env: Env) -> Address {
        Self::load_admin(&env)
    }

    /// Grant a boost to a player. Admin only.
    ///
    /// Panics with `DuplicateId` if an active boost with the same id exists,
    /// and with `CapExceeded` if the player already has
    /// `MAX_BOOSTS_PER_PLAYER` active boosts.
    pub fn admin_grant_boost(env: Env, player: Address, boost: Boost) {
        Self::load_admin(&env).require_auth();
        Self::insert_boost(&env, &player, boost);
    }

    /// Add a boost for the calling player. Requires the player's auth.
    pub fn add_boost(env: Env, player: Address, boost: Boost) {
        player.require_auth();
        Self::insert_boost(&env, &player, boost);
    }

    /// Revoke one boost from a player. Admin only.
    /// Revoking an id the player does not hold is a no-op.
    pub fn admin_revoke_boost(env: Env, player: Address, boost_id: u128) {
        Self::load_admin(&env).require_auth();
        let boosts = Self::load_boosts(&env, &player);
        let mut kept: Vec<Boost> = Vec::new(&env);
        let mut removed = false;
        for boost in boosts.iter() {
            if boost.id == boost_id {
                removed = true;
            } else {
                kept.push_back(boost);
            }
        }
        if removed {
            Self::store_boosts(&env, &player, &kept);
        }
    }

    /// Remove all boosts for a player. Admin only (end-of-season reset).
    pub fn clear_boosts(env: Env, player: Address) {
        Self::load_admin(&env).require_auth();
        env.storage()
            .persistent()
            .remove(&DataKey::Boosts(player));
    }

    /// Return the player's boosts that are currently active.
    pub fn get_active_boosts(env: Env, player: Address) -> Vec<Boost> {
        let boosts = Self::load_boosts(&env, &player);
        Self::filter_active(&env, &boosts)
    }

    /// Total multiplier for a player in basis points (10000 = 1.0x).
    ///
    /// Formula: `10000 * product(multiplicative) * (10000 + sum(additive)) / 10000^2`,
    /// computed with per-step integer division.
    pub fn calculate_total_boost(env: Env, player: Address) -> u32 {
        let boosts = Self::get_active_boosts(env.clone(), player);
        let base = BASE_BPS as u128;

        let mut multiplicative: u128 = base;
        let mut additive_sum: u128 = 0;
        for boost in boosts.iter() {
            match boost.boost_type {
                BoostType::Multiplicative => {
                    multiplicative = multiplicative * (boost.value as u128) / base;
                }
                BoostType::Additive => {
                    additive_sum += boost.value as u128;
                }
            }
        }

        let total = multiplicative * (base + additive_sum) / base;
        u32::try_from(total).expect("Overflow")
    }
}

impl TycoonBoostSystem {
    fn load_admin(env: &Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("NotInitialized")
    }

    fn load_boosts(env: &Env, player: &Address) -> Vec<Boost> {
        env.storage()
            .persistent()
            .get(&DataKey::Boosts(player.clone()))
            .unwrap_or(Vec::new(env))
    }

    fn store_boosts(env: &Env, player: &Address, boosts: &Vec<Boost>) {
        let key = DataKey::Boosts(player.clone());
        env.storage().persistent().set(&key, boosts);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
    }

    fn is_active(env: &Env, boost: &Boost) -> bool {
        boost.expires_at_ledger == 0 || env.ledger().sequence() < boost.expires_at_ledger
    }

    fn filter_active(env: &Env, boosts: &Vec<Boost>) -> Vec<Boost> {
        let mut active: Vec<Boost> = Vec::new(env);
        for boost in boosts.iter() {
            if Self::is_active(env, &boost) {
                active.push_back(boost);
            }
        }
        active
    }

    /// Prune expired boosts, enforce id uniqueness and the cap, then store.
    fn insert_boost(env: &Env, player: &Address, boost: Boost) {
        let mut active = Self::filter_active(env, &Self::load_boosts(env, player));

        for existing in active.iter() {
            if existing.id == boost.id {
                panic!("DuplicateId");
            }
        }
        if active.len() >= MAX_BOOSTS_PER_PLAYER {
            panic!("CapExceeded");
        }

        active.push_back(boost);
        Self::store_boosts(env, player, &active);
    }
}
