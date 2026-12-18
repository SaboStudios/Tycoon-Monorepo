/// Behavior-contract tests for `mint_raw` / `test_mint`.
///
/// Documented contract:
///   - Mint a voucher directly via `test_mint` (bypasses admin check, token_id explicit).
///   - The recipient's balance increases by exactly `amount`.
///   - A "Mint" event is emitted for the recipient, token_id, and amount.
///   - Zero-amount mints are no-ops: balance and owned count are unchanged.
///   - `OwnedTokenCount` increments only on the 0 → non-zero balance transition.
///   - Minting to the same (owner, token_id) twice accumulates balances.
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
}
