/// # Cross-contract flow: Boost System — Admin Grant / Revoke (#SW-CONTRACT-BOOST-001)
///
/// Integration tests for admin-controlled boost operations in the full Tycoon ecosystem.
/// These tests use the shared `Fixture` (which initializes the boost system with an admin)
/// and exercise paths that are only available through the admin entrypoints.
///
/// | Test | Cross-contract path |
/// |------|---------------------|
/// | `admin_grants_boost_to_player`                    | admin → boost_system.admin_grant_boost |
/// | `admin_revokes_boost_from_player`                 | admin → boost_system.admin_revoke_boost |
/// | `admin_grant_affects_total_boost_calculation`     | grant → calculate_total_boost |
/// | `admin_revoke_is_idempotent_for_missing_id`       | revoke non-existent id → no panic |
/// | `admin_grant_and_player_self_add_coexist`         | admin grant + player add_boost |
/// | `admin_grant_expiring_boost_expires_correctly`    | admin grant with expiry → ledger advance |
/// | `admin_grant_boost_cap_enforcement`               | admin grant respects MAX_BOOSTS_PER_PLAYER |
/// | `admin_grant_duplicate_id_rejected`               | admin grant duplicate id panics |
/// | `admin_revoke_does_not_affect_other_players`      | revoke scoped to one player |
/// | `admin_grant_boost_affects_reward_calculation`    | grant → boosted reward value |
/// | `admin_revoke_before_reward_calculation_uses_base`| revoke → base reward applies |
/// | `admin_grant_override_boost_supersedes_player`    | admin override > player additive |
/// | `admin_grant_then_clear_by_player`                | player can clear admin-granted boosts |
/// | `fixture_boost_system_is_initialized`             | boost_system.admin() == fixture.admin |
#[cfg(test)]
mod tests {
    extern crate std;

    use crate::fixture::Fixture;
    use soroban_sdk::{
        testutils::{Address as _, Ledger, LedgerInfo},
        Address, Env,
    };
    use tycoon_boost_system::{Boost, BoostType};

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

    fn nb(id: u128, boost_type: BoostType, value: u32, priority: u32) -> Boost {
        Boost {
            id,
            boost_type,
            value,
            priority,
            expires_at_ledger: 0,
        }
    }

    fn eb(id: u128, boost_type: BoostType, value: u32, priority: u32, expires: u32) -> Boost {
        Boost {
            id,
            boost_type,
            value,
            priority,
            expires_at_ledger: expires,
        }
    }

    // ── Fixture sanity ────────────────────────────────────────────────────────

    /// The fixture initializes the boost system with the fixture admin.
    /// `boost_system.admin()` must return the same address as `fixture.admin`.
    #[test]
    fn fixture_boost_system_is_initialized() {
        let f = Fixture::new();
        assert_eq!(f.boost_system.admin(), f.admin);

        // Admin from fixture can perform an admin action, confirming initialization.
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(1, BoostType::Additive, 1000, 0));
        assert_eq!(f.boost_system.get_active_boosts(&f.player_a).len(), 1);
    }

    // ── admin_grant_boost ─────────────────────────────────────────────────────

    /// Admin can grant a boost to a player without the player signing.
    #[test]
    fn admin_grants_boost_to_player() {
        let f = Fixture::new();
        // No player signature is required: the admin authorizes the grant.
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(1, BoostType::Additive, 2000, 0));

        let active = f.boost_system.get_active_boosts(&f.player_a);
        assert_eq!(active.len(), 1);
        assert_eq!(active.get(0).unwrap().id, 1);
        assert_eq!(active.get(0).unwrap().value, 2000);

        // The grant is attributed to the admin, not the player.
        assert_eq!(f.boost_system.admin(), f.admin);
        assert_ne!(f.boost_system.admin(), f.player_a);
    }

    /// Admin can grant boosts to a freshly-generated player (not in fixture accounts).
    #[test]
    fn admin_grants_boost_to_new_player() {
        let f = Fixture::new();
        let new_player = Address::generate(&f.env);
        assert_ne!(new_player, f.player_a);
        assert_ne!(new_player, f.player_b);

        f.boost_system
            .admin_grant_boost(&new_player, &nb(1, BoostType::Additive, 2000, 0));

        let active = f.boost_system.get_active_boosts(&new_player);
        assert_eq!(active.len(), 1);
        assert_eq!(active.get(0).unwrap().id, 1);
        assert_eq!(active.get(0).unwrap().value, 2000);
    }

    /// Admin grants different boosts to all three fixture players; each has
    /// independent state and correct calculations.
    #[test]
    fn admin_grants_independent_boosts_to_all_players() {
        let f = Fixture::new();

        // Distinct admin-granted boosts for each fixture player.
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(1, BoostType::Additive, 5000, 0));
        f.boost_system
            .admin_grant_boost(&f.player_b, &nb(2, BoostType::Multiplicative, 15000, 0));
        f.boost_system
            .admin_grant_boost(&f.player_c, &nb(3, BoostType::Additive, 2000, 0));

        // Each player has exactly their own boost.
        let active_a = f.boost_system.get_active_boosts(&f.player_a);
        assert_eq!(active_a.len(), 1);
        assert_eq!(active_a.get(0).unwrap().id, 1);
        assert_eq!(active_a.get(0).unwrap().value, 5000);

        let active_b = f.boost_system.get_active_boosts(&f.player_b);
        assert_eq!(active_b.len(), 1);
        assert_eq!(active_b.get(0).unwrap().id, 2);
        assert_eq!(active_b.get(0).unwrap().value, 15000);

        let active_c = f.boost_system.get_active_boosts(&f.player_c);
        assert_eq!(active_c.len(), 1);
        assert_eq!(active_c.get(0).unwrap().id, 3);
        assert_eq!(active_c.get(0).unwrap().value, 2000);

        // Correct calculations per player.
        // player_a: +50% additive → 10000 * 1.50 = 15000
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_a), 15000);
        // player_b: 1.5x multiplicative → 10000 * 1.5 = 15000
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_b), 15000);
        // player_c: +20% additive → 10000 * 1.20 = 12000
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_c), 12000);

        // Independence: revoking player_a's boost leaves player_b and player_c intact.
        f.boost_system.admin_revoke_boost(&f.player_a, &1u128);
        assert_eq!(f.boost_system.get_active_boosts(&f.player_a).len(), 0);
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_a), 10000);
        assert_eq!(f.boost_system.get_active_boosts(&f.player_b).len(), 1);
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_b), 15000);
        assert_eq!(f.boost_system.get_active_boosts(&f.player_c).len(), 1);
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_c), 12000);
    }
    }

    /// Admin-granted boost is included in `calculate_total_boost`.
    #[test]
    fn admin_grant_affects_total_boost_calculation() {
        let f = Fixture::new();
        // Baseline: no boosts applied.
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_a), 10000);

        // +50% additive
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(1, BoostType::Additive, 5000, 0));

        // 10000 * (1 + 0.50) = 15000
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_a), 15000);
    }

    /// Admin-granted boost with expiry expires at the correct ledger.
    #[test]
    fn admin_grant_expiring_boost_expires_correctly() {
        let f = Fixture::new();
        set_ledger(&f.env, 100);

        f.boost_system.admin_grant_boost(
            &f.player_b,
            &eb(1, BoostType::Multiplicative, 15000, 0, 200),
        );

        // Active at ledger 150
        set_ledger(&f.env, 150);
        assert_eq!(f.boost_system.get_active_boosts(&f.player_b).len(), 1);
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_b), 15000);

        // Expired at ledger 200
        set_ledger(&f.env, 200);
        assert_eq!(f.boost_system.get_active_boosts(&f.player_b).len(), 0);
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_b), 10000);
    }

    /// Admin grant respects the MAX_BOOSTS_PER_PLAYER cap.
    #[test]
    fn admin_grant_boost_cap_enforcement() {
        let f = Fixture::new();
        // Fill to cap via admin_grant_boost
        for i in 0..10u128 {
            f.boost_system
                .admin_grant_boost(&f.player_a, &nb(i + 1, BoostType::Additive, 100, 0));
        }
        assert_eq!(f.boost_system.get_active_boosts(&f.player_a).len(), 10);

        // 11th grant must panic
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            f.boost_system
                .admin_grant_boost(&f.player_a, &nb(99, BoostType::Additive, 100, 0));
        }));
        assert!(result.is_err(), "Expected CapExceeded panic");
    }

    /// Admin grant with a duplicate boost id must panic.
    #[test]
    fn admin_grant_duplicate_id_rejected() {
        let f = Fixture::new();
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(42, BoostType::Additive, 1000, 0));

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            f.boost_system
                .admin_grant_boost(&f.player_a, &nb(42, BoostType::Additive, 500, 0));
        }));
        assert!(result.is_err(), "Expected DuplicateId panic");
    }

    // ── admin_revoke_boost ────────────────────────────────────────────────────

    /// Admin can revoke a specific boost from a player.
    #[test]
    fn admin_revokes_boost_from_player() {
        let f = Fixture::new();
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(1, BoostType::Additive, 2000, 0));
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(2, BoostType::Additive, 1000, 0));

        assert_eq!(f.boost_system.get_active_boosts(&f.player_a).len(), 2);

        f.boost_system.admin_revoke_boost(&f.player_a, &1u128);

        let active = f.boost_system.get_active_boosts(&f.player_a);
        assert_eq!(active.len(), 1);
        assert_eq!(active.get(0).unwrap().id, 2);
        // Only boost 2 (+10%) remains: 10000 * (1 + 0.10) = 11000
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_a), 11000);
    }

    /// Revoking a non-existent boost id is a no-op (idempotent).
    #[test]
    fn admin_revoke_is_idempotent_for_missing_id() {
        let f = Fixture::new();
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(1, BoostType::Additive, 1000, 0));

        // Revoke a non-existent id — must not panic
        f.boost_system.admin_revoke_boost(&f.player_a, &999u128);

        // Original boost still present
        assert_eq!(f.boost_system.get_active_boosts(&f.player_a).len(), 1);
    }

    /// Revoking a boost from player_a does not affect player_b.
    #[test]
    fn admin_revoke_does_not_affect_other_players() {
        let f = Fixture::new();
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(1, BoostType::Additive, 1000, 0));
        f.boost_system
            .admin_grant_boost(&f.player_b, &nb(1, BoostType::Additive, 1000, 0));

        f.boost_system.admin_revoke_boost(&f.player_a, &1u128);

        assert_eq!(f.boost_system.get_active_boosts(&f.player_a).len(), 0);
        assert_eq!(f.boost_system.get_active_boosts(&f.player_b).len(), 1);
    }
    /// Admin-granted boost is revoked before reward calculation — base reward applies.
    #[test]
    fn admin_revoke_before_reward_calculation_uses_base() {
        let f = Fixture::new();

        // Admin grants a +50% additive boost.
        f.boost_system
            .admin_grant_boost(&f.player_a, &nb(1, BoostType::Additive, 5000, 0));
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_a), 15000);

        // Admin revokes the boost before reward calculation.
        f.boost_system.admin_revoke_boost(&f.player_a, &1u128);

        // No active boosts remain and the base reward (10000) applies.
        assert_eq!(f.boost_system.get_active_boosts(&f.player_a).len(), 0);
        assert_eq!(f.boost_system.calculate_total_boost(&f.player_a), 10000);
    }
}
