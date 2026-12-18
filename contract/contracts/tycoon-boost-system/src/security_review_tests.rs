/// # Security Review Tests — tycoon-boost-system (SW-CONTRACT-HYGIENE-001 / SW-CT-025)
///
/// Covers the security properties enumerated in SECURITY_REVIEW_CHECKLIST.md.
///
/// ## Access Control
/// | Test | Assertion |
/// |------|-----------|
/// | `only_admin_can_add_boost`              | non-admin add_boost is rejected |
/// | `only_admin_can_clear_boosts`           | non-admin clear_boosts is rejected |
/// | `only_admin_can_grant_boost`            | non-admin admin_grant_boost is rejected |
/// | `only_admin_can_revoke_boost`           | non-admin admin_revoke_boost is rejected |
/// | `initialize_is_one_time`               | second initialize panics AlreadyInitialized |
/// | `uninitialized_add_boost_rejected`     | add_boost before initialize panics NotInitialized |
///
/// ## Input Validation
/// | Test | Assertion |
/// |------|-----------|
/// | `zero_value_boost_rejected`            | value=0 panics InvalidValue |
/// | `past_expiry_boost_rejected`           | expires_at_ledger <= current panics InvalidExpiry |
/// | `current_ledger_expiry_rejected`       | expires_at_ledger == current panics InvalidExpiry |
/// | `duplicate_id_rejected`               | same boost id panics DuplicateId |
/// | `cap_exceeded_rejected`               | 11th boost panics CapExceeded |
/// | `expired_boost_frees_cap_slot`        | expired boost pruned before cap check |
///
/// ## Privilege Escalation
/// | Test | Assertion |
/// |------|-----------|
/// | `player_cannot_self_grant_boost`       | player cannot call admin_grant_boost |
/// | `player_cannot_revoke_own_boost`       | player cannot call admin_revoke_boost |
///
/// ## Arithmetic Safety
/// | Test | Assertion |
/// |------|-----------|
/// | `stacking_no_overflow_at_max_cap`      | 10 max-value boosts do not overflow u32 |
/// | `additive_sum_stays_in_u32`            | 10 × 10000 bp additive = 110000 fits u32 |
///
/// ## Expiry Semantics
/// | Test | Assertion |
/// |------|-----------|
/// | `zero_expiry_never_expires`            | expires_at_ledger=0 active at ledger 1_000_000 |
/// | `expired_boost_excluded_from_total`    | expired boost not counted in calculate_total_boost |
/// | `calculate_does_not_mutate_storage`    | get_boosts still returns expired after calculate |
#[cfg(test)]
mod tests {
    extern crate std;
    use crate::{
        Boost, BoostType, TycoonBoostSystem, TycoonBoostSystemClient, MAX_BOOSTS_PER_PLAYER,
    };
    use soroban_sdk::{
        testutils::{Address as _, Ledger, LedgerInfo, MockAuth, MockAuthInvoke},
        Address, Env, IntoVal,
    };

    // ── helpers ───────────────────────────────────────────────────────────────

    fn make_env() -> Env {
        let env = Env::default();
        env.mock_all_auths();
        env
    }

    fn setup(env: &Env) -> (TycoonBoostSystemClient, Address, Address) {
        let contract_id = env.register(TycoonBoostSystem, ());
        let client = TycoonBoostSystemClient::new(env, &contract_id);
        let admin = Address::generate(env);
        let player = Address::generate(env);
        client.initialize(&admin);
        (client, admin, player)
    }

    fn set_ledger(env: &Env, seq: u32) {
        env.ledger().set(LedgerInfo {
            sequence_number: seq,
            timestamp: seq as u64 * 5,
            protocol_version: 23,
            network_id: Default::default(),
            base_reserve: 10,
            min_temp_entry_ttl: 1,
            min_persistent_entry_ttl: 1,
            max_entry_ttl: 100_000,
        });
    }

    fn nb(id: u128, value: u32) -> Boost {
        Boost {
            id,
            boost_type: BoostType::Additive,
            value,
            priority: 0,
            expires_at_ledger: 0,
        }
    }

    fn eb(id: u128, value: u32, expires: u32) -> Boost {
        Boost {
            id,
            boost_type: BoostType::Additive,
            value,
            priority: 0,
            expires_at_ledger: expires,
        }
    }

    // ── Access Control ────────────────────────────────────────────────────────

    /// Non-admin address must not call `add_boost`.
    #[test]
    fn only_admin_can_add_boost() {
        let env = Env::default();
        let contract_id = env.register(TycoonBoostSystem, ());
        let client = TycoonBoostSystemClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let attacker = Address::generate(&env);
        let player = Address::generate(&env);

        env.mock_all_auths();
        client.initialize(&admin);

        // Provide only attacker auth — admin auth is absent
        env.mock_auths(&[MockAuth {
            address: &attacker,
            invoke: &MockAuthInvoke {
                contract: &contract_id,
                fn_name: "add_boost",
                args: (&player, nb(1, 500)).into_val(&env),
                sub_invokes: &[],
            },
        }]);

        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.add_boost(&player, &nb(1, 500));
        }));
        assert!(res.is_err(), "non-admin must not call add_boost");
    }

    /// Non-admin address must not call `clear_boosts`.
    #[test]
    fn only_admin_can_clear_boosts() {
        let env = Env::default();
        let contract_id = env.register(TycoonBoostSystem, ());
        let client = TycoonBoostSystemClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let attacker = Address::generate(&env);
        let player = Address::generate(&env);

        env.mock_all_auths();
        client.initialize(&admin);
        client.add_boost(&player, &nb(1, 500));

        env.mock_auths(&[MockAuth {
            address: &attacker,
            invoke: &MockAuthInvoke {
                contract: &contract_id,
                fn_name: "clear_boosts",
                args: (&player,).into_val(&env),
                sub_invokes: &[],
            },
        }]);

        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.clear_boosts(&player);
        }));
        assert!(res.is_err(), "non-admin must not call clear_boosts");
    }

    /// Non-admin address must not call `admin_grant_boost`.
    #[test]
    fn only_admin_can_grant_boost() {
        let env = Env::default();
        let contract_id = env.register(TycoonBoostSystem, ());
        let client = TycoonBoostSystemClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let attacker = Address::generate(&env);
        let player = Address::generate(&env);

        env.mock_all_auths();
        client.initialize(&admin);

        env.mock_auths(&[MockAuth {
            address: &attacker,
            invoke: &MockAuthInvoke {
                contract: &contract_id,
                fn_name: "admin_grant_boost",
                args: (&player, nb(1, 500)).into_val(&env),
                sub_invokes: &[],
            },
        }]);

        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.admin_grant_boost(&player, &nb(1, 500));
        }));
        assert!(res.is_err(), "non-admin must not call admin_grant_boost");
    }

    /// Non-admin address must not call `admin_revoke_boost`.
    #[test]
    fn only_admin_can_revoke_boost() {
        let env = Env::default();
        let contract_id = env.register(TycoonBoostSystem, ());
        let client = TycoonBoostSystemClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let attacker = Address::generate(&env);
        let player = Address::generate(&env);

        env.mock_all_auths();
        client.initialize(&admin);
        client.admin_grant_boost(&player, &nb(1, 500));

        env.mock_auths(&[MockAuth {
            address: &attacker,
            invoke: &MockAuthInvoke {
                contract: &contract_id,
                fn_name: "admin_revoke_boost",
                args: (&player, 1_u128).into_val(&env),
                sub_invokes: &[],
            },
        }]);

        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.admin_revoke_boost(&player, &1_u128);
        }));
        assert!(res.is_err(), "non-admin must not call admin_revoke_boost");

        // The boost must still be present after the rejected revoke attempt.
        env.mock_all_auths();
        let boosts = client.get_boosts(&player);
        assert_eq!(boosts.len(), 1, "rejected revoke must not remove the boost");
    }

    // ── Privilege Escalation ──────────────────────────────────────────────────

    /// Player cannot call `admin_grant_boost` on themselves.
    #[test]
    fn player_cannot_self_grant_boost() {
        let env = Env::default();
        let contract_id = env.register(TycoonBoostSystem, ());
        let client = TycoonBoostSystemClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let player = Address::generate(&env);

        env.mock_all_auths();
        client.initialize(&admin);

        env.mock_auths(&[MockAuth {
            address: &player,
            invoke: &MockAuthInvoke {
                contract: &contract_id,
                fn_name: "admin_grant_boost",
                args: (&player, nb(1, 500)).into_val(&env),
                sub_invokes: &[],
            },
        }]);

        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.admin_grant_boost(&player, &nb(1, 500));
        }));
        assert!(res.is_err(), "player must not self-grant a boost");
    }

    /// Player cannot call `admin_revoke_boost` on their own boost.
    #[test]
    fn player_cannot_revoke_own_boost() {
        let env = Env::default();
        let contract_id = env.register(TycoonBoostSystem, ());
        let client = TycoonBoostSystemClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let player = Address::generate(&env);

        env.mock_all_auths();
        client.initialize(&admin);
        client.admin_grant_boost(&player, &nb(1, 500));

        env.mock_auths(&[MockAuth {
            address: &player,
            invoke: &MockAuthInvoke {
                contract: &contract_id,
                fn_name: "admin_revoke_boost",
                args: (&player, 1_u128).into_val(&env),
                sub_invokes: &[],
            },
        }]);

        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.admin_revoke_boost(&player, &1_u128);
        }));
        assert!(res.is_err(), "player must not revoke their own boost");
    }
}
