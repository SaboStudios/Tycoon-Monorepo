#![allow(dead_code)]
use soroban_sdk::{Address, Env, Symbol};

/// Emit a FundsWithdrawn events
pub fn emit_funds_withdrawn(env: &Env, token: &Address, to: &Address, amount: u128) {
    let topics = (Symbol::new(env, "FundsWithdrawn"), token, to);
    #[allow(deprecated)]
    env.events().publish(topics, amount);
}

/// Emit a PlayerRemovedFromGame event
pub fn emit_player_removed_from_game(env: &Env, game_id: u128, player: &Address, turn_count: u32) {
    let topics = (Symbol::new(env, "PlayerRemovedFromGame"), game_id, player);
    #[allow(deprecated)]
    env.events().publish(topics, turn_count);
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Events;
    use soroban_sdk::{vec, IntoVal, TryFromVal};

    #[test]
    fn emit_funds_withdrawn_publishes_documented_event() {
        let env = Env::default();
        let token = Address::generate(&env);
        let to = Address::generate(&env);
        let amount: u128 = 1_234_567;

        emit_funds_withdrawn(&env, &token, &to, amount);

        let events = env.events().all();
        assert_eq!(events.len(), 1);

        let (contract, topics, data) = events.get(0).unwrap();
        assert_eq!(contract, env.current_contract_address());

        let expected_topics = vec![
            &env,
            Symbol::new(&env, "FundsWithdrawn").into_val(&env),
            token.into_val(&env),
            to.into_val(&env),
        ];
        assert_eq!(topics, expected_topics);

        let emitted_amount = u128::try_from_val(&env, &data).unwrap();
        assert_eq!(emitted_amount, amount);
    }
}
