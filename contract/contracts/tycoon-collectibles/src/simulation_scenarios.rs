extern crate std;

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

// ─────────────────────────────────────────────────────────────────────────────
// Issue #2259 – mint_collectible
//
// Documented behaviour:
//   • Mint a new collectible as a backend reward
//   • Restricted to backend minter or admin only
//   • Returns the newly created token_id
// ─────────────────────────────────────────────────────────────────────────────

fn setup_collectibles(env: &Env) -> (Address, TycoonCollectiblesClient) {
    let contract_id = env.register(TycoonCollectibles, ());
    let client = TycoonCollectiblesClient::new(env, &contract_id);
    let admin = Address::generate(env);
    client.initialize(&admin);
    (admin, client)
}

#[test]
fn test_mint_collectible_admin_returns_token_id() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let recipient = Address::generate(&env);

    // CashTiered perk (1), strength 3
    let token_id = client.mint_collectible(&admin, &recipient, &1u32, &3u32).unwrap();

    // Must return the newly created token_id
    assert!(token_id >= 2_000_000_000, "token_id should be in collectible range");

    // Recipient must hold exactly 1 unit
    assert_eq!(client.balance_of(&recipient, &token_id), 1);
}

#[test]
fn test_mint_collectible_backend_minter_returns_token_id() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let minter = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.set_backend_minter(&admin, &minter);

    // ExtraTurn perk (5), strength 0
    let token_id = client.mint_collectible(&minter, &recipient, &5u32, &0u32).unwrap();

    assert!(token_id >= 2_000_000_000);
    assert_eq!(client.balance_of(&recipient, &token_id), 1);
}

#[test]
fn test_mint_collectible_unauthorized_fails() {
    let env = Env::default();
    env.mock_all_auths();
    let (_admin, client) = setup_collectibles(&env);
    let stranger = Address::generate(&env);
    let recipient = Address::generate(&env);

    let result = client.try_mint_collectible(&stranger, &recipient, &1u32, &1u32);
    assert!(result.is_err(), "unauthorized caller must be rejected");
}

#[test]
fn test_mint_collectible_invalid_perk_zero_fails() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let recipient = Address::generate(&env);

    // perk 0 is None — must be rejected
    let result = client.try_mint_collectible(&admin, &recipient, &0u32, &1u32);
    assert!(result.is_err(), "perk 0 (None) must be rejected");
}

#[test]
fn test_mint_collectible_invalid_perk_out_of_range_fails() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let recipient = Address::generate(&env);

    // perk 12 is out of range
    let result = client.try_mint_collectible(&admin, &recipient, &12u32, &0u32);
    assert!(result.is_err(), "perk > 11 must be rejected");
}

// ─────────────────────────────────────────────────────────────────────────────
// Issue #2260 – tokens_of_owner_page
//
// Documented behaviour:
//   • Get a page of tokens owned by an address
//   • Returns a Vec of token IDs for the specified page (0-indexed)
//   • Page size is limited to prevent gas limit issues
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_tokens_of_owner_page_basic_pagination() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let recipient = Address::generate(&env);

    // Mint 5 collectibles to recipient
    for perk in 1u32..=5 {
        client.mint_collectible(&admin, &recipient, &perk, &0u32).unwrap();
    }

    // Page 0, size 3 → first 3 tokens
    let page0 = client.tokens_of_owner_page(&recipient, &0u32, &3u32).unwrap();
    assert_eq!(page0.len(), 3);

    // Page 1, size 3 → remaining 2 tokens
    let page1 = client.tokens_of_owner_page(&recipient, &1u32, &3u32).unwrap();
    assert_eq!(page1.len(), 2);

    // Pages must not overlap
    for id0 in page0.iter() {
        for id1 in page1.iter() {
            assert_ne!(id0, id1, "pages must not share token IDs");
        }
    }
}

#[test]
fn test_tokens_of_owner_page_out_of_bounds_returns_empty() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let recipient = Address::generate(&env);

    client.mint_collectible(&admin, &recipient, &1u32, &1u32).unwrap();

    // Page 5 is way beyond the single token — must return empty vec, not panic
    let page = client.tokens_of_owner_page(&recipient, &5u32, &10u32).unwrap();
    assert_eq!(page.len(), 0);
}

#[test]
fn test_tokens_of_owner_page_zero_size_fails() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let recipient = Address::generate(&env);

    client.mint_collectible(&admin, &recipient, &1u32, &1u32).unwrap();

    // page_size 0 must be rejected
    let result = client.try_tokens_of_owner_page(&recipient, &0u32, &0u32);
    assert!(result.is_err(), "page_size 0 must be rejected");
}

#[test]
fn test_tokens_of_owner_page_exceeds_max_size_fails() {
    let env = Env::default();
    env.mock_all_auths();
    let (_admin, client) = setup_collectibles(&env);
    let owner = Address::generate(&env);

    // MAX_PAGE_SIZE is 100; requesting 101 must be rejected
    let result = client.try_tokens_of_owner_page(&owner, &0u32, &101u32);
    assert!(result.is_err(), "page_size > MAX_PAGE_SIZE must be rejected");
}

// ─────────────────────────────────────────────────────────────────────────────
// Issue #2261 – iterate_owned_tokens
//
// Documented behaviour:
//   • Iterator pattern for gas-safe enumeration
//   • Returns a batch of tokens starting from start_index, and a boolean
//     indicating if more tokens exist
//   • Use this for iterating through all tokens without hitting gas limits
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn test_iterate_owned_tokens_has_more_flag() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let recipient = Address::generate(&env);

    // Mint 5 collectibles
    for perk in 1u32..=5 {
        client.mint_collectible(&admin, &recipient, &perk, &0u32).unwrap();
    }

    // Fetch first 3; has_more must be true
    let (batch0, has_more0) = client
        .iterate_owned_tokens(&recipient, &0u32, &3u32)
        .unwrap();
    assert_eq!(batch0.len(), 3);
    assert!(has_more0, "has_more must be true when tokens remain");

    // Fetch next 3 from index 3; only 2 left so has_more must be false
    let (batch1, has_more1) = client
        .iterate_owned_tokens(&recipient, &3u32, &3u32)
        .unwrap();
    assert_eq!(batch1.len(), 2);
    assert!(!has_more1, "has_more must be false when no tokens remain");
}

#[test]
fn test_iterate_owned_tokens_full_coverage() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let recipient = Address::generate(&env);

    let mut expected_ids: std::vec::Vec<u128> = std::vec::Vec::new();
    for perk in 1u32..=5 {
        let id = client
            .mint_collectible(&admin, &recipient, &perk, &0u32)
            .unwrap();
        expected_ids.push(id);
    }

    // Iterate with batch size 2 and collect all token IDs
    let mut collected: std::vec::Vec<u128> = std::vec::Vec::new();
    let mut start = 0u32;
    loop {
        let (batch, has_more) = client
            .iterate_owned_tokens(&recipient, &start, &2u32)
            .unwrap();
        for id in batch.iter() {
            collected.push(id);
        }
        if !has_more {
            break;
        }
        start += 2;
    }

    assert_eq!(collected.len(), 5, "must iterate over all 5 tokens");
    // All expected IDs must appear in the collected set
    for id in &expected_ids {
        assert!(collected.contains(id), "token {id} missing from iteration");
    }
}

#[test]
fn test_iterate_owned_tokens_past_end_returns_empty_no_more() {
    let env = Env::default();
    env.mock_all_auths();
    let (admin, client) = setup_collectibles(&env);
    let recipient = Address::generate(&env);

    client.mint_collectible(&admin, &recipient, &1u32, &1u32).unwrap();

    // Start index beyond total should return empty vec and has_more = false
    let (batch, has_more) = client
        .iterate_owned_tokens(&recipient, &99u32, &10u32)
        .unwrap();
    assert_eq!(batch.len(), 0);
    assert!(!has_more);
}

#[test]
fn test_iterate_owned_tokens_zero_batch_size_fails() {
    let env = Env::default();
    env.mock_all_auths();
    let (_admin, client) = setup_collectibles(&env);
    let owner = Address::generate(&env);

    let result = client.try_iterate_owned_tokens(&owner, &0u32, &0u32);
    assert!(result.is_err(), "batch_size 0 must be rejected");
}
