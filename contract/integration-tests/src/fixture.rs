//! Shared test fixture for the boost integration tests.
//!
//! Registers the `TycoonBoostSystem` contract, initializes it with a fixed
//! admin, and provides three player addresses.

use soroban_sdk::{testutils::Address as _, Address, Env};
use tycoon_boost_system::{TycoonBoostSystem, TycoonBoostSystemClient};

pub struct Fixture {
    /// Leaked so the client can borrow it for `'static`. Each fixture owns
    /// one test environment for the duration of the test process.
    pub env: &'static Env,
    pub admin: Address,
    pub player_a: Address,
    pub player_b: Address,
    pub player_c: Address,
    pub boost_system: TycoonBoostSystemClient<'static>,
}

impl Fixture {
    pub fn new() -> Self {
        let env: &'static Env = Box::leak(Box::new(Env::default()));
        env.mock_all_auths();

        let admin = Address::generate(env);
        let contract_id = env.register(TycoonBoostSystem, ());
        let boost_system = TycoonBoostSystemClient::new(env, &contract_id);
        boost_system.initialize(&admin);

        let player_a = Address::generate(env);
        let player_b = Address::generate(env);
        let player_c = Address::generate(env);

        Self {
            env,
            admin,
            player_a,
            player_b,
            player_c,
            boost_system,
        }
    }
}
