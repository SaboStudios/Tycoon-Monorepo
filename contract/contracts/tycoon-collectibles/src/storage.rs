use crate::types::{BaseURIConfig, CollectibleMetadata, Perk};
use soroban_sdk::{Address, Env, Vec};

const ADMIN_KEY: &str = "ADMIN";
const MINTER_KEY: &str = "MINTER";
const BALANCE_PREFIX: &str = "BAL";
const PAUSED_KEY: &str = "PAUSED";
const PERK_PREFIX: &str = "PERK";
const STRENGTH_PREFIX: &str = "STRENGTH";
const OWNED_TOKENS_PREFIX: &str = "OWNED";
const TOKEN_INDEX_PREFIX: &str = "TIDX";
const NEXT_TOKEN_ID_KEY: &str = "NEXT_TID";
const METADATA_PREFIX: &str = "META";
const BASE_URI_KEY: &str = "BASE_URI";
const STATE_VERSION_KEY: &str = "STATE_VER";

/// Get the current state version
pub fn get_state_version(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&STATE_VERSION_KEY)
        .unwrap_or(0)
}

/// Set the current state version
pub fn set_state_version(env: &Env, version: u32) {
    env.storage().instance().set(&STATE_VERSION_KEY, &version);
}

/// Check if admin is set
pub fn has_admin(env: &Env) -> bool {
    env.storage().instance().has(&ADMIN_KEY)
}

/// Set the contract admin
pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&ADMIN_KEY, admin);
}

/// Get the contract admin
pub fn get_admin(env: &Env) -> Address {
    env.storage().instance().get(&ADMIN_KEY).unwrap()
}

/// Check if contract is paused
pub fn is_paused(env: &Env) -> bool {
    env.storage().instance().get(&PAUSED_KEY).unwrap_or(false)
}

/// Set pause state
pub fn set_paused(env: &Env, paused: bool) {
    env.storage().instance().set(&PAUSED_KEY, &paused);
}

/// Get balance for a specific token
pub fn get_balance(env: &Env, owner: &Address, token_id: u128) -> u64 {
    let key = (BALANCE_PREFIX, owner.clone(), token_id);
    env.storage().persistent().get(&key).unwrap_or(0)
}

/// Set balance for a specific token
pub fn set_balance(env: &Env, owner: &Address, token_id: u128, amount: u64) {
    let key = (BALANCE_PREFIX, owner.clone(), token_id);
    if amount == 0 {
        env.storage().persistent().remove(&key);
    } else {
        env.storage().persistent().set(&key, &amount);
    }
}

/// Set perk for a token
pub fn set_perk(env: &Env, token_id: u128, perk: Perk) {
    let key = (PERK_PREFIX, token_id);
    env.storage().persistent().set(&key, &perk);
}

/// Get perk for a token
pub fn get_perk(env: &Env, token_id: u128) -> Perk {
    let key = (PERK_PREFIX, token_id);
    env.storage().persistent().get(&key).unwrap_or(Perk::None)
}

/// Set strength for a token
pub fn set_strength(env: &Env, token_id: u128, strength: u32) {
    let key = (STRENGTH_PREFIX, token_id);
    env.storage().persistent().set(&key, &strength);
}

/// Get strength for a token
pub fn get_strength(env: &Env, token_id: u128) -> u32 {
    let key = (STRENGTH_PREFIX, token_id);
    env.storage().persistent().get(&key).unwrap_or(0)
}

/// Get the owned tokens Vec for an address
pub fn get_owned_tokens_vec(env: &Env, owner: &Address) -> Vec<u128> {
    let key = (OWNED_TOKENS_PREFIX, owner.clone());
    env.storage()
        .persistent()
        .get(&key)
        .unwrap_or(Vec::new(env))
}

/// Set the owned tokens Vec for an address
pub fn set_owned_tokens_vec(env: &Env, owner: &Address, tokens: &Vec<u128>) {
    let key = (OWNED_TOKENS_PREFIX, owner.clone());
    if tokens.is_empty() {
        env.storage().persistent().remove(&key);
    } else {
        env.storage().persistent().set(&key, tokens);
    }
}

/// Get the index of a token in an owner's token list
pub fn get_token_index(env: &Env, owner: &Address, token_id: u128) -> Option<u32> {
    let key = (TOKEN_INDEX_PREFIX, owner.clone(), token_id);
    env.storage().persistent().get(&key)
}

/// Set the index of a token in an owner's token list
pub fn set_token_index(env: &Env, owner: &Address, token_id: u128, index: u32) {
    let key = (TOKEN_INDEX_PREFIX, owner.clone(), token_id);
    env.storage().persistent().set(&key, &index);
}

/// Remove the index entry for a token
pub fn remove_token_index(env: &Env, owner: &Address, token_id: u128) {
    let key = (TOKEN_INDEX_PREFIX, owner.clone(), token_id);
    env.storage().persistent().remove(&key);
}

// ========================
// Shop Storage Functions
// ========================

use crate::types::{CollectiblePrice, ShopConfig};
use tycoon_lib::fees::FeeConfig;

const SHOP_CONFIG_KEY: &str = "SHOP_CFG";
const FEE_CONFIG_KEY: &str = "FEE_CFG";
const PRICE_PREFIX: &str = "PRICE";
const STOCK_PREFIX: &str = "STOCK";

/// Check if shop configuration is set
pub fn has_shop_config(env: &Env) -> bool {
    env.storage().instance().has(&SHOP_CONFIG_KEY)
}

/// Set shop configuration (token addresses)
pub fn set_shop_config(env: &Env, config: &ShopConfig) {
    env.storage().instance().set(&SHOP_CONFIG_KEY, config);
}

/// Get shop configuration
pub fn get_shop_config(env: &Env) -> Option<ShopConfig> {
    env.storage().instance().get(&SHOP_CONFIG_KEY)
}

/// Set fee configuration
pub fn set_fee_config(env: &Env, config: &FeeConfig) {
    env.storage().instance().set(&FEE_CONFIG_KEY, config);
}

/// Get fee configuration
pub fn get_fee_config(env: &Env) -> Option<FeeConfig> {
    env.storage().instance().get(&FEE_CONFIG_KEY)
}

/// Set price for a collectible
pub fn set_collectible_price(env: &Env, token_id: u128, price: &CollectiblePrice) {
    let key = (PRICE_PREFIX, token_id);
    env.storage().persistent().set(&key, price);
}

/// Get price for a collectible
pub fn get_collectible_price(env: &Env, token_id: u128) -> Option<CollectiblePrice> {
    let key = (PRICE_PREFIX, token_id);
    env.storage().persistent().get(&key)
}

/// Set shop stock for a collectible
pub fn set_shop_stock(env: &Env, token_id: u128, amount: u64) {
    let key = (STOCK_PREFIX, token_id);
    if amount == 0 {
        env.storage().persistent().remove(&key);
    } else {
        env.storage().persistent().set(&key, &amount);
    }
}

/// Get shop stock for a collectible
pub fn get_shop_stock(env: &Env, token_id: u128) -> u64 {
    let key = (STOCK_PREFIX, token_id);
    env.storage().persistent().get(&key).unwrap_or(0)
}

pub fn set_minter(env: &Env, minter: &Address) {
    env.storage().instance().set(&MINTER_KEY, minter);
}

pub fn get_minter(env: &Env) -> Option<Address> {
    env.storage().instance().get(&MINTER_KEY)
}

/// Collectible ID offset for reward collectibles (2 billion)
pub const COLLECTIBLE_ID_OFFSET: u128 = 2_000_000_000;

/// Get the next available token ID
pub fn get_next_token_id(env: &Env) -> u128 {
    env.storage()
        .instance()
        .get(&NEXT_TOKEN_ID_KEY)
        .unwrap_or(1)
}

/// Set the next available token ID
pub fn set_next_token_id(env: &Env, token_id: u128) {
    env.storage().instance().set(&NEXT_TOKEN_ID_KEY, &token_id);
}

/// Increment and return the next token ID
pub fn increment_token_id(env: &Env) -> u128 {
    let current = get_next_token_id(env);
    set_next_token_id(env, current + 1);
    current
}

/// Get the next available collectible ID (in the 2e9+ range)
pub fn get_next_collectible_id(env: &Env) -> u128 {
    let current = get_next_token_id(env);
    // Initialize to offset if this is the first collectible
    let collectible_id = if current < COLLECTIBLE_ID_OFFSET {
        COLLECTIBLE_ID_OFFSET
    } else {
        current
    };
    set_next_token_id(env, collectible_id + 1);
    collectible_id
}

// ========================
// Metadata Storage Functions
// ========================

/// Set metadata for a collectible token
pub fn set_metadata(env: &Env, token_id: u128, metadata: &CollectibleMetadata) {
    let key = (METADATA_PREFIX, token_id);
    env.storage().persistent().set(&key, metadata);
}

/// Get metadata for a collectible token
pub fn get_metadata(env: &Env, token_id: u128) -> Option<CollectibleMetadata> {
    let key = (METADATA_PREFIX, token_id);
    env.storage().persistent().get(&key)
}

/// Check if metadata exists for a token
pub fn has_metadata(env: &Env, token_id: u128) -> bool {
    let key = (METADATA_PREFIX, token_id);
    env.storage().persistent().has(&key)
}

/// Set base URI configuration (admin only)
pub fn set_base_uri_config(env: &Env, config: &BaseURIConfig) {
    env.storage().instance().set(&BASE_URI_KEY, config);
}

/// Get base URI configuration
pub fn get_base_uri_config(env: &Env) -> Option<BaseURIConfig> {
    env.storage().instance().get(&BASE_URI_KEY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::String;

    #[test]
    fn test_set_base_uri_config_updates_config() {
        let env = Env::default();
        let admin = Address::generate(&env);
        set_admin(&env, &admin);

        let config = BaseURIConfig {
            base_uri: String::from_str(&env, "https://example.com/"),
            enabled: true,
        };

        set_base_uri_config(&env, &config);

        let stored = get_base_uri_config(&env).expect("base URI config should be set");
        assert_eq!(stored.base_uri, config.base_uri);
        assert_eq!(stored.enabled, config.enabled);
    }

    #[test]
    #[should_panic]
    fn test_set_base_uri_config_requires_admin() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let non_admin = Address::generate(&env);
        set_admin(&env, &admin);

        let config = BaseURIConfig {
            base_uri: String::from_str(&env, "https://example.com/"),
            enabled: true,
        };

        // Non-admin must not be able to set base URI config.
        assert_eq!(get_admin(&env), non_admin);
        set_base_uri_config(&env, &config);
    }
}
