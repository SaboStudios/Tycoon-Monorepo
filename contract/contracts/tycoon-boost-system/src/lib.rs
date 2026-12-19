//! Tycoon Boost System Contract
//!
//! This contract manages boost tokens, multipliers, and boost calculations
//! for the Tycoon game ecosystem.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, Vec};

mod simulation_scenarios;

#[cfg(test)]
mod test;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Boost {
    pub id: u64,
    pub owner: Address,
    pub boost_type: u32,
    pub multiplier: u32,
    pub duration: u64,
    pub active: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoostConfig {
    pub admin: Address,
    pub max_multiplier: u32,
    pub min_multiplier: u32,
}

#[contract]
pub struct TycoonBoostSystem;

#[contractimpl]
impl TycoonBoostSystem {
    /// Initialize the boost system with an admin address and multiplier bounds.
    pub fn initialize(env: Env, admin: Address, min_multiplier: u32, max_multiplier: u32) {
        admin.require_auth();
        let config = BoostConfig {
            admin,
            max_multiplier,
            min_multiplier,
        };
        env.storage().instance().set(&String::from_str(&env, "config"), &config);
    }

    /// Grant an admin boost to a player.
    pub fn grant_admin_boost(
        env: Env,
        admin: Address,
        player: Address,
        boost_type: u32,
        multiplier: u32,
        duration: u64,
    ) -> u64 {
        admin.require_auth();
        let config: BoostConfig = env
            .storage()
            .instance()
            .get(&String::from_str(&env, "config"))
            .expect("not initialized");
        assert!(admin == config.admin, "only admin can grant boosts");
        assert!(
            multiplier >= config.min_multiplier && multiplier <= config.max_multiplier,
            "multiplier out of bounds"
        );

        let next_id: u64 = env
            .storage()
            .instance()
            .get(&String::from_str(&env, "next_id"))
            .unwrap_or(1);

        let boost = Boost {
            id: next_id,
            owner: player.clone(),
            boost_type,
            multiplier,
            duration,
            active: true,
        };

        env.storage()
            .persistent()
            .set(&(String::from_str(&env, "boost"), next_id), &boost);

        let mut player_boosts: Vec<u64> = env
            .storage()
            .persistent()
            .get(&(String::from_str(&env, "player_boosts"), player.clone()))
            .unwrap_or(Vec::new(&env));
        player_boosts.push_back(next_id);
        env.storage()
            .persistent()
            .set(&(String::from_str(&env, "player_boosts"), player), &player_boosts);

        env.storage()
            .instance()
            .set(&String::from_str(&env, "next_id"), &(next_id + 1));

        next_id
    }

    /// Calculate the total boost multiplier for a player.
    pub fn calculate_total_boost(env: Env, player: Address) -> u32 {
        let player_boosts: Vec<u64> = env
            .storage()
            .persistent()
            .get(&(String::from_str(&env, "player_boosts"), player))
            .unwrap_or(Vec::new(&env));

        let mut total: u32 = 1;
        for id in player_boosts.iter() {
            if let Some(boost) = env
                .storage()
                .persistent()
                .get::<_, Boost>(&(String::from_str(&env, "boost"), id))
            {
                if boost.active {
                    total = total.saturating_mul(boost.multiplier);
                }
            }
        }
        total
    }

    /// Get a boost by id.
    pub fn get_boost(env: Env, id: u64) -> Option<Boost> {
        env.storage()
            .persistent()
            .get(&(String::from_str(&env, "boost"), id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_sim_01_new_player_receives_admin_boost() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, TycoonBoostSystem);
        let client = TycoonBoostSystemClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let player = Address::generate(&env);

        client.initialize(&admin, &1, &10);

        let boost_id = client.grant_admin_boost(&admin, &player, &1, &3, &100);
        assert_eq!(boost_id, 1);

        let boost = client.get_boost(&boost_id).expect("boost should exist");
        assert_eq!(boost.owner, player);
        assert_eq!(boost.multiplier, 3);
        assert!(boost.active);

        let total = client.calculate_total_boost(&player);
        assert_eq!(total, 3);
    }

    #[test]
    fn test_sim_01_new_player_receives_admin_boost_scenario() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, TycoonBoostSystem);
        let client = TycoonBoostSystemClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let player = Address::generate(&env);

        client.initialize(&admin, &1, &10);

        let boost_id = client.grant_admin_boost(&admin, &player, &1, &2, &50);
        assert_eq!(boost_id, 1);

        let boost = client.get_boost(&boost_id).expect("boost should exist");
        assert_eq!(boost.owner, player);
        assert_eq!(boost.multiplier, 2);
        assert!(boost.active);

        let total = client.calculate_total_boost(&player);
        assert_eq!(total, 2);
    }
}
