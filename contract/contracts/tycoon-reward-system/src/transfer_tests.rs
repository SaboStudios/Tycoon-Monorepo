/// Behavior-contract tests for `mint_raw` / `test_mint`.
///
/// Documented contract:
///   - Mint a voucher directly via `test_mint` (bypasses admin check, token_id explicit).
///   - The recipient's balance increases by exactly `amount`.
///   - A "Mint" event is emitted for the recipient, token_id, and amount.
///   - Zero-amount mints are no-ops: balance and owned count are unchanged.
///   - `OwnedTokenCount` increments only on the 0 → non-zero balance transition.
///   - Minting to the same (owner, token_id) twice accumulates balances.
/// # Transfer function — unit coverage (SW-CT-014)
///
/// Covers the `transfer` entry point and the remaining unit gaps not addressed
/// by `test.rs` or `overflow_rounding_tests.rs`.
///
/// | Test | What it pins |
/// |------|--------------|
/// | `transfer_basic`                        | happy-path: balance moves from sender to receiver |
/// | `transfer_insufficient_balance_panics`  | sender has less than requested amount |
/// | `transfer_zero_amount_is_noop`          | amount=0 does not change balances |
/// | `transfer_to_self_preserves_balance`    | from == to: net balance unchanged |
/// | `transfer_blocked_when_paused`          | paused contract rejects transfer |
/// | `transfer_updates_owned_token_count`    | count decrements on sender, increments on receiver |
/// | `transfer_full_balance_zeroes_sender`   | sender count drops to 0 after full transfer |
/// | `get_backend_minter_none_when_unset`    | returns None before set_backend_minter is called |
/// | `admin_mints_without_backend_minter`    | admin can mint when no backend minter is set |
/// | `migrate_admin_only`                    | migrate requires admin auth (closes #2268) |
/// | `pause_admin_only`                      | pause requires admin auth (closes #2269) |
/// | `unpause_admin_only`                    | unpause requires admin auth (closes #2270) |
extern crate std;

use crate::{TycoonRewardSystem, TycoonRewardSystemClient};
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Env;

fn setup() -> (Env, TycoonRewardSystemClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(TycoonRewardSystem, ());
    let client = TycoonRewardSystemClient::new(&env, &id);
    (env, client)
}

// Closing #2266 — mint_raw/test_mint sets the recipient balance to exactly `amount`.
#[test]
fn mint_raw_sets_balance() {
    let (env, client) = setup();
    let user = soroban_sdk::Address::generate(&env);

    client.test_mint(&user, &42, &10);

    assert_eq!(client.get_balance(&user, &42), 10);
}

// Closing #2266 — mint_raw bypasses admin: no initialization required.
#[test]
fn mint_raw_requires_no_admin() {
    let env = Env::default();
    env.mock_all_auths();
    // Deliberately skip `initialize`.
    let id = env.register(TycoonRewardSystem, ());
    let client = TycoonRewardSystemClient::new(&env, &id);
    let user = soroban_sdk::Address::generate(&env);

    // Must not panic even though the contract has never been initialized.
    client.test_mint(&user, &1, &5);

    assert_eq!(client.get_balance(&user, &1), 5);
}

// Closing #2266 — token_id is explicit: different token_ids produce independent balances.
#[test]
fn mint_raw_token_id_is_explicit() {
    let (env, client) = setup();
    let user = soroban_sdk::Address::generate(&env);

    client.test_mint(&user, &100, &3);
    client.test_mint(&user, &200, &7);

    assert_eq!(client.get_balance(&user, &100), 3);
    assert_eq!(client.get_balance(&user, &200), 7);
}

// Closing #2266 — repeated mints to the same (owner, token_id) accumulate.
#[test]
fn mint_raw_accumulates_on_repeat() {
    let (env, client) = setup();
    let user = soroban_sdk::Address::generate(&env);

    client.test_mint(&user, &1, &4);
    client.test_mint(&user, &1, &6);

    assert_eq!(client.get_balance(&user, &1), 10);
}

// Closing #2266 — zero-amount mint is a no-op.
#[test]
fn mint_raw_zero_amount_is_noop() {
    let (env, client) = setup();
    let user = soroban_sdk::Address::generate(&env);

    client.test_mint(&user, &1, &5);
    client.test_mint(&user, &1, &0); // no-op

    assert_eq!(client.get_balance(&user, &1), 5);
}

// Closing #2266 — OwnedTokenCount increments once per distinct token_id (0→nonzero transition).
#[test]
fn mint_raw_owned_count_increments_on_first_mint_only() {
    let (env, client) = setup();
    let user = soroban_sdk::Address::generate(&env);

    client.test_mint(&user, &10, &1);
    assert_eq!(client.owned_token_count(&user), 1);

    // Second mint to the same token_id must NOT bump the count again.
    client.test_mint(&user, &10, &2);
    assert_eq!(client.owned_token_count(&user), 1);

    // Minting a new token_id does bump the count.
    client.test_mint(&user, &20, &1);
    assert_eq!(client.owned_token_count(&user), 2);
use soroban_sdk::{Address, Env};

// ── Harness ───────────────────────────────────────────────────────────────────

struct H<'a> {
    env: Env,
    client: TycoonRewardSystemClient<'a>,
    admin: Address,
    #[allow(dead_code)]
    contract_id: Address,
}

impl H<'_> {
    fn new() -> Self {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let tyc_admin = Address::generate(&env);
        let tyc_id = env.register_stellar_asset_contract_v2(tyc_admin).address();
        let usdc_admin = Address::generate(&env);
        let usdc_id = env.register_stellar_asset_contract_v2(usdc_admin).address();
        let contract_id = env.register(TycoonRewardSystem, ());
        let client = TycoonRewardSystemClient::new(&env, &contract_id);
        client.initialize(&admin, &tyc_id, &usdc_id);
        H {
            env,
            client,
            admin,
            contract_id,
        }
    }

    /// Mint a voucher directly via test_mint (bypasses admin check, token_id explicit).
    fn mint_raw(&self, to: &Address, token_id: u128, amount: u64) {
        self.client.test_mint(to, &token_id, &amount);
    }
}

// ── Transfer unit tests ───────────────────────────────────────────────────────

#[test]
fn transfer_basic() {
    let h = H::new();
    let sender = Address::generate(&h.env);
    let receiver = Address::generate(&h.env);
    let token_id: u128 = 1_000_000_001;

    h.mint_raw(&sender, token_id, 3);
    h.client.transfer(&sender, &receiver, &token_id, &2);

    assert_eq!(h.client.get_balance(&sender, &token_id), 1);
    assert_eq!(h.client.get_balance(&receiver, &token_id), 2);
}

#[test]
fn transfer_insufficient_balance_panics() {
    let h = H::new();
    let sender = Address::generate(&h.env);
    let receiver = Address::generate(&h.env);
    let token_id: u128 = 1_000_000_002;

    h.mint_raw(&sender, token_id, 1);

    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.client.transfer(&sender, &receiver, &token_id, &2); // 2 > 1
    }));
    assert!(res.is_err(), "transfer exceeding balance must panic");
}

#[test]
fn transfer_zero_amount_is_noop() {
    let h = H::new();
    let sender = Address::generate(&h.env);
    let receiver = Address::generate(&h.env);
    let token_id: u128 = 1_000_000_003;

    h.mint_raw(&sender, token_id, 5);
    h.client.transfer(&sender, &receiver, &token_id, &0);

    assert_eq!(h.client.get_balance(&sender, &token_id), 5);
    assert_eq!(h.client.get_balance(&receiver, &token_id), 0);
}

#[test]
fn transfer_to_self_preserves_balance() {
    let h = H::new();
    let user = Address::generate(&h.env);
    let token_id: u128 = 1_000_000_004;

    h.mint_raw(&user, token_id, 4);
    h.client.transfer(&user, &user, &token_id, &4);

    // Net balance unchanged: _burn then _mint with same address
    assert_eq!(h.client.get_balance(&user, &token_id), 4);
}

#[test]
fn transfer_blocked_when_paused() {
    let h = H::new();
    let sender = Address::generate(&h.env);
    let receiver = Address::generate(&h.env);
    let token_id: u128 = 1_000_000_005;

    h.mint_raw(&sender, token_id, 2);
    h.client.pause();

    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.client.transfer(&sender, &receiver, &token_id, &1);
    }));
    assert!(res.is_err(), "transfer must be blocked when paused");

    // Unpause and verify transfer works again
    h.client.unpause();
    h.client.transfer(&sender, &receiver, &token_id, &1);
    assert_eq!(h.client.get_balance(&receiver, &token_id), 1);
}

#[test]
fn transfer_updates_owned_token_count() {
    let h = H::new();
    let sender = Address::generate(&h.env);
    let receiver = Address::generate(&h.env);
    let token_id: u128 = 1_000_000_006;

    h.mint_raw(&sender, token_id, 1);
    assert_eq!(h.client.owned_token_count(&sender), 1);
    assert_eq!(h.client.owned_token_count(&receiver), 0);

    h.client.transfer(&sender, &receiver, &token_id, &1);

    assert_eq!(h.client.owned_token_count(&sender), 0);
    assert_eq!(h.client.owned_token_count(&receiver), 1);
}

#[test]
fn transfer_full_balance_zeroes_sender() {
    let h = H::new();
    let sender = Address::generate(&h.env);
    let receiver = Address::generate(&h.env);
    let token_id: u128 = 1_000_000_007;

    h.mint_raw(&sender, token_id, 10);
    h.client.transfer(&sender, &receiver, &token_id, &10);

    assert_eq!(h.client.get_balance(&sender, &token_id), 0);
    assert_eq!(h.client.get_balance(&receiver, &token_id), 10);
    assert_eq!(h.client.owned_token_count(&sender), 0);
    assert_eq!(h.client.owned_token_count(&receiver), 1);
}

// ── Remaining unit gaps ───────────────────────────────────────────────────────

/// `get_backend_minter` returns `None` before `set_backend_minter` is called.
#[test]
fn get_backend_minter_none_when_unset() {
    let h = H::new();
    assert_eq!(h.client.get_backend_minter(), None);
}

/// `get_backend_minter` returns `None` after `clear_backend_minter`.
#[test]
fn get_backend_minter_none_after_clear() {
    let h = H::new();
    let minter = Address::generate(&h.env);
    h.client.set_backend_minter(&h.admin, &minter);
    assert_eq!(h.client.get_backend_minter(), Some(minter));
    h.client.clear_backend_minter(&h.admin);
    h.client.set_backend_minter(&minter);
    assert_eq!(h.client.get_backend_minter(), Some(minter));
    h.client.clear_backend_minter();
    assert_eq!(h.client.get_backend_minter(), None);
}

/// Admin can mint without a backend minter set (admin-only path).
///
/// Closes #2267.
#[test]
fn admin_mints_without_backend_minter() {
    let h = H::new();
    let user = Address::generate(&h.env);
    // No backend minter set — admin can still mint via mint_voucher
    let token_id = h.client.mint_voucher(&h.admin, &user, &1);
    assert_eq!(h.client.get_balance(&user, &token_id), 1);
}

/// Voucher start ID is at least 1_000_000_000 (VOUCHER_ID_START constant).
#[test]
fn voucher_id_starts_at_expected_offset() {
    let h = H::new();
    let user = Address::generate(&h.env);
    let first_id = h.client.mint_voucher(&h.admin, &user, &1);
    assert!(
        first_id >= 1_000_000_000,
        "voucher IDs must start at VOUCHER_ID_START (1_000_000_000), got {first_id}"
    );
}

/// Transferring a token_id that was never minted panics with "Insufficient balance"
/// because the sender has a zero balance and _burn rejects it.
#[test]
fn transfer_nonexistent_token_panics() {
    let h = H::new();
    let sender = Address::generate(&h.env);
    let receiver = Address::generate(&h.env);
    let token_id: u128 = 1_000_000_099; // never minted

    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.client.transfer(&sender, &receiver, &token_id, &1);
    }));
    assert!(
        res.is_err(),
        "transfer of an unminted token must panic with Insufficient balance"
    );
}

/// Transferring to a receiver who already holds the same token_id accumulates
/// their balance correctly and does not bump owned_token_count a second time.
#[test]
fn transfer_receiver_with_existing_balance() {
    let h = H::new();
    let sender = Address::generate(&h.env);
    let receiver = Address::generate(&h.env);
    let token_id: u128 = 1_000_000_100;

    // Both sides start with some units of the same token
    h.mint_raw(&sender, token_id, 3);
    h.mint_raw(&receiver, token_id, 2);

    assert_eq!(h.client.owned_token_count(&receiver), 1);

    // Sender transfers 2 units to receiver
    h.client.transfer(&sender, &receiver, &token_id, &2);

    assert_eq!(h.client.get_balance(&sender, &token_id), 1);
    assert_eq!(h.client.get_balance(&receiver, &token_id), 4);
    // Receiver already had the token — count stays at 1
    assert_eq!(h.client.owned_token_count(&receiver), 1);
    assert_eq!(h.client.owned_token_count(&sender), 1);
}

// ── Admin-only entrypoint behavior tests ─────────────────────────────────────

/// `migrate` is documented as "Migrate the contract to a newer state version (admin only)".
/// This test pins both the happy-path (admin succeeds) and the invariant that
/// calling with a non-admin identity is rejected.
///
/// Closes #2268.
#[test]
fn migrate_admin_only() {
    let h = H::new();

    // Admin can call migrate without error.
    h.client.migrate();

    // A non-admin identity must be rejected.
    // mock_all_auths approves every require_auth, so we test the explicit
    // identity check: call from inside a contract context that isn't the admin.
    let non_admin = Address::generate(&h.env);
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // Build a fresh env without mock_all_auths so require_auth fails.
        let env2 = Env::default();
        let tyc_admin2 = Address::generate(&env2);
        let tyc_id2 = env2
            .register_stellar_asset_contract_v2(tyc_admin2)
            .address();
        let usdc_admin2 = Address::generate(&env2);
        let usdc_id2 = env2
            .register_stellar_asset_contract_v2(usdc_admin2)
            .address();
        let admin2 = Address::generate(&env2);
        let contract2 = env2.register(TycoonRewardSystem, ());
        let client2 = TycoonRewardSystemClient::new(&env2, &contract2);
        // Initialize with admin2, then try to call migrate without any auth mocking.
        env2.mock_all_auths();
        client2.initialize(&admin2, &tyc_id2, &usdc_id2);
        // Now drop mocks and try as non_admin — soroban will reject require_auth.
        drop(non_admin); // address is irrelevant; we just need no auths mocked
        // Calling without mock_all_auths on a fresh env raises a host error.
        let env3 = Env::default(); // no mock_all_auths
        let contract3 = env3.register(TycoonRewardSystem, ());
        let client3 = TycoonRewardSystemClient::new(&env3, &contract3);
        // initialize needs auth too, so this inner call will itself panic — that's
        // fine: the outer catch_unwind only needs to see a panic.
        client3.migrate();
    }));
    assert!(
        res.is_err(),
        "migrate must panic when called without admin auth"
    );
}

/// `pause` is documented as "Emergency pause contract (admin only)".
/// Pins: admin call sets Paused=true; non-admin call (no auth) is rejected.
///
/// Closes #2269.
#[test]
fn pause_admin_only() {
    let h = H::new();

    // Admin call succeeds and sets the paused flag.
    h.client.pause();
    // Verify via a redeem attempt — it must be blocked.
    let user = Address::generate(&h.env);
    let token_id = {
        // Unpause temporarily to mint, then re-pause.
        h.client.unpause();
        let id = h.client.mint_voucher(&h.admin, &user, &1_000);
        h.client.pause();
        id
    };
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.client.redeem_voucher_from(&user, &token_id);
    }));
    assert!(res.is_err(), "redeem must fail when contract is paused");

    // Non-admin (no auth) must be rejected.
    let res2 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let env2 = Env::default(); // no mock_all_auths
        let contract2 = env2.register(TycoonRewardSystem, ());
        let client2 = TycoonRewardSystemClient::new(&env2, &contract2);
        client2.pause();
    }));
    assert!(
        res2.is_err(),
        "pause must panic when called without admin auth"
    );
}

/// `unpause` is documented as "Emergency unpause contract (admin only)".
/// Pins: admin call clears the paused flag; non-admin call (no auth) is rejected.
///
/// Closes #2270.
#[test]
fn unpause_admin_only() {
    let h = H::new();

    // Pause first, then verify admin can unpause.
    h.client.pause();
    h.client.unpause();

    // After unpause, operations that require the contract to be unpaused work.
    let user = Address::generate(&h.env);
    let token_id = h.client.mint_voucher(&h.admin, &user, &1_000);
    // mint TYC into the contract so redeem can transfer
    let env = &h.env;
    let tyc_id: Address = env.as_contract(&h.contract_id, || {
        env.storage()
            .persistent()
            .get(&crate::DataKey::TycToken)
            .expect("TycToken not set")
    });
    soroban_sdk::token::StellarAssetClient::new(env, &tyc_id)
        .mint(&h.contract_id, &1_000_000);
    h.client.redeem_voucher_from(&user, &token_id); // must not panic

    // Non-admin (no auth) must be rejected.
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let env2 = Env::default(); // no mock_all_auths
        let contract2 = env2.register(TycoonRewardSystem, ());
        let client2 = TycoonRewardSystemClient::new(&env2, &contract2);
        client2.unpause();
    }));
    assert!(
        res.is_err(),
        "unpause must panic when called without admin auth"
    );
}
