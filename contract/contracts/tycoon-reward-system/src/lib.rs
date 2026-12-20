#![no_std]
use soroban_sdk::{contract, contracterror, contractevent, contractimpl, contracttype, symbol_short, Address, Env, Symbol};

const VOUCHER_ID_START: u128 = 1_000_000_000;

/// Stable error codes for the reward contract.
///
/// Discriminants are pinned so the backend can branch on a number instead of
/// matching host error text. Do not renumber existing variants.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RewardError {
    /// "Already initialized"
    AlreadyInitialized = 1,
    /// "Contract is paused"
    ContractPaused = 2,
    /// "Insufficient balance"
    InsufficientBalance = 3,
    /// "Invalid token: not in allowlist"
    InvalidToken = 4,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PausedEvent {
    #[topic]
    pub admin: Address,
    pub paused: bool,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnpausedEvent {
    #[topic]
    pub admin: Address,
    pub paused: bool,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    // (Owner, TokenID) -> Amount
    Balance(Address, u128),
    // TokenID -> Value
    VoucherValue(u128),
    // TokenID -> Perk Enum (u32)
    CollectiblePerk(u128),
    // TokenID -> Strength
    CollectibleStrength(u128),
    // TokenID -> Price
    CollectibleTyc(u128),
    CollectibleUsdc(u128),
    Admin,
    TycToken,
    UsdcToken,
    VoucherCount,
    Paused,
    // Backend minter address (optional - None if not set)
    BackendMinter,
    // (Owner) -> Total distinct vouchers owned
    OwnedTokenCount(Address),
    StateVersion,
    // Running sum of VoucherValue for vouchers with non-zero supply
    VoucherLiability,
}

#[contract]
pub struct TycoonRewardSystem;

#[contractimpl]
impl TycoonRewardSystem {
    pub fn initialize(e: Env, admin: Address, tyc_token: Address, usdc_token: Address) -> Result<(), RewardError> {
        if e.storage().persistent().has(&DataKey::Admin) {
            return Err(RewardError::AlreadyInitialized);
        }
        // Require the admin to authorize initialization before any storage write
        admin.require_auth();
        // Batch all initialization writes together
        e.storage().instance().set(&DataKey::Admin, &admin);
        e.storage().instance().set(&DataKey::TycToken, &tyc_token);
        e.storage().instance().set(&DataKey::UsdcToken, &usdc_token);
        e.storage().instance().set(&DataKey::VoucherCount, &VOUCHER_ID_START);
        e.storage().instance().set
        }
        // Require the admin to authorize initialization before any storage write
        admin.require_auth();
        // Batch all initialization writes together
        e.storage().persistent().set(&DataKey::Admin, &admin);
        e.storage().persistent().set(&DataKey::TycToken, &tyc_token);
        e.storage().persistent().set(&DataKey::UsdcToken, &usdc_token);
        e.storage().persistent().set(&DataKey::VoucherCount, &VOUCHER_ID_START);
        e.storage().persistent().set(&DataKey::Paused, &false);
        e.storage().persistent().set(&DataKey::StateVersion, &1u32);
        e.storage().persistent().set(&DataKey::VoucherLiability, &0u128);
        Ok(())
    }

    /// Migrate the contract to a newer state version (admin only)
    pub fn migrate(e: Env) {
        let admin: Address = e
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized");
        admin.require_auth();

        let current_version: u32 = e
            .storage()
            .instance()
            .get(&DataKey::StateVersion)
            .unwrap_or(0);

        if current_version == 0 {
            e.storage().instance().set(&DataKey::StateVersion, &1u32);
        }
    }

    /// Emergency pause contract (admin only)
    pub fn pause(e: Env) {
        let admin: Address = e
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized");
        admin.require_auth();
        e.storage().persistent().set(&DataKey::Paused, &true);
        PausedEvent {
            admin: admin.clone(),
            paused: true,
        }
        .publish(&e);
    }

    /// Emergency unpause contract (admin only)
    pub fn unpause(e: Env) {
        let admin: Address = e
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized");
        admin.require_auth();
        e.storage().persistent().set(&DataKey::Paused, &false);
        UnpausedEvent {
            admin: admin.clone(),
            paused: false,
        }
        .publish(&e);
    }

    /// Set the backend minter address (admin only)
    pub fn set_backend_minter(e: Env, new_minter: Address) {
        let admin: Address = e
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized");
        admin.require_auth();
        e.storage().instance().set(&DataKey::BackendMinter, &new_minter);
        #[allow(deprecated)]
        e.events().publish((symbol_short!("set_min"), new_minter), ());
    }

    /// Clear the backend minter address (admin only)
    pub fn clear_backend_minter(e: Env) {
        let admin: Address = e
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized");
        admin.require_auth();
        e.storage().instance().remove(&DataKey::BackendMinter);
        #[allow(deprecated)]
        e.events().publish((symbol_short!("clr_min"),), ());
    }

    /// Get the current backend minter address. Returns None if not set.
    pub fn get_backend_minter(e: Env) -> Option<Address> {
        // Single read — avoids the has() + get() double-read pattern
        e.storage().instance().get(&DataKey::BackendMinter)
    }

    /// Mint a voucher. `tyc_value` is stored as `u128` but must fit in `i128`
    /// (the token amount type); values above `i128::MAX` cannot be redeemed.
    pub fn mint_voucher(e: Env, caller: Address, to: Address, tyc_value: u128) -> Result<u128, RewardError> {
        // Single read for admin — reused for both auth check and comparison
        let admin: Address = e
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized");
        caller.require_auth();

        // Single read for BackendMinter — replaces has() + get() double-read
        let backend_minter: Option<Address> =
            e.storage().instance().get(&DataKey::BackendMinter);

        let is_authorized = caller == admin
            || backend_minter.map_or(false, |m| m == caller);

        if !is_authorized {
            panic!("Unauthorized: only admin or backend minter can mint");
        }

        // Reject minting while paused, before any storage or token change
        if e.storage()
            .instance()
            .get::<DataKey, bool>(&DataKey::Paused)
            .unwrap_or(false)
        {
            panic!("Contract is paused");
        }

        // Reject zero-value vouchers before consuming an id or emitting events.
        // Stable error string so the backend can map it deterministically.
        if tyc_value == 0 {
            panic!("Invalid voucher value: must be greater than zero");
        }

        // Read-increment-write in one block; no intermediate clone needed
        let token_id: u128 = e
            .storage()
            .instance()
            .get(&DataKey::VoucherCount)
            .unwrap_or(VOUCHER_ID_START);
        e.storage()
            .instance()
            .set(&DataKey::VoucherCount, &(token_id + 1));

        e.storage()
            .persistent()
            .set(&DataKey::VoucherValue(token_id), &tyc_value);
        Self::_extend_voucher_ttl(&e, &DataKey::VoucherValue(token_id));

        // _mint emits its own "Mint" event; no extra event needed here
        Self::_mint(&e, to.clone(), token_id, 1);

        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("V_Mint"), to, token_id), tyc_value);

        token_id
    }

    pub fn redeem_voucher(_e: Env, _token_id: u128) {
        panic!("Use redeem_voucher_from instead");
    }

    pub fn redeem_voucher_from(e: Env, redeemer: Address, token_id: u128) {
        redeemer.require_auth();

        // Single read for Paused — unwrap_or avoids a separate has() check
        if e.storage()
            .instance()
            .get::<DataKey, bool>(&DataKey::Paused)
            .unwrap_or(false)
        {
            panic!("Contract is paused");
        }

        // Reject zero-value vouchers before consuming an id or emitting events.
        // Stable error string so the backend can map it deterministically.
        if tyc_value == 0 {
            panic!("Invalid voucher value: must be greater than zero");
        }
        }

        // Read-increment-write in one block; no intermediate clone needed
        let token_id: u128 = e
            .storage()
            .persistent()
            .get(&DataKey::VoucherCount)
            .unwrap_or(VOUCHER_ID_START);
        let next_id = token_id
            .checked_add(1)
            .expect("Voucher counter overflow");
        e.storage()
            .persistent()
            .set(&DataKey::VoucherCount, &next_id);

        e.storage()
            .persistent()
            .set(&DataKey::VoucherValue(token_id), &tyc_value);

        // Track outstanding voucher liability so withdrawals cannot drain backing
        let liability: u128 = e
            .storage()
            .persistent()
            .get(&DataKey::VoucherLiability)
            .unwrap_or(0);
        e.storage()
            .persistent()
            .set(&DataKey::VoucherLiability, &(liability + tyc_value));

        // _mint emits its own "Mint" event; no extra event needed here
        Self::_mint(&e, to.clone(), token_id, 1);

        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("V_Mint"), to, token_id), tyc_value);

        Ok(token_id)
    }

    pub fn redeem_voucher_from(e: Env, redeemer: Address, token_id: u128) -> Result<(), RewardError> {
        redeemer.require_auth();

        // Single read for Paused — unwrap_or avoids a separate has() check
        if e.storage()
            .persistent()
            .get::<DataKey, bool>(&DataKey::Paused)
            .unwrap_or(false)
        {
            return Err(RewardError::ContractPaused);
        }

        let tyc_value: u128 = e
            .storage()
            .persistent()
            .get(&DataKey::VoucherValue(token_id))
            .expect("Invalid token_id");

        // Checked conversion before burn: reject values that do not fit in i128
        // so we never burn a voucher we cannot pay out.
        let payout: i128 = match i128::try_from(tyc_value) {
            Ok(v) => v,
            Err(_) => panic!("Voucher value overflows i128"),
        };

        // Burn first (validates balance), then transfer
        Self::_burn(&e, redeemer.clone(), token_id, 1);

        let tyc_token: Address = e
            .storage()
            .instance()
            .get(&DataKey::TycToken)
            .expect("Not initialized");

        soroban_sdk::token::Client::new(&e, &tyc_token).transfer(
            &e.current_contract_address(),
            &redeemer,
            &payout,
        );

        // Remove voucher value entry after successful transfer
        e.storage().persistent().remove(&DataKey::VoucherValue(token_id));

        // Redeemed voucher no longer counts toward outstanding liability
        let liability: u128 = e
            .storage()
            .persistent()
            .get(&DataKey::VoucherLiability)
            .unwrap_or(0);
        e.storage()
            .persistent()
            .set(&DataKey::VoucherLiability, &liability.saturating_sub(tyc_value));

        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("Redeem"), redeemer, token_id), tyc_value);

        Ok(())
    }

    /// Withdraw funds from the contract (admin only). `amount` is `u128` but
    /// must fit in `i128` (the token amount type).
    pub fn withdraw_funds(e: Env, token: Address, to: Address, amount: u128) {
        let admin: Address = e
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized");
        admin.require_auth();

        // Checked conversion before transfer: reject values that do not fit in i128
        let payout: i128 = match i128::try_from(amount) {
            Ok(v) => v,
            Err(_) => panic!("Withdraw amount overflows i128"),
        };

        // Reject withdrawals that would underfund outstanding vouchers
        let liability: u128 = e
            .storage()
            .instance()
            .get(&DataKey::TycToken)
            .expect("Not initialized");
        let usdc_token: Address = e
            .storage()
            .instance()
            .get(&DataKey::UsdcToken)
            .expect("Not initialized");

        if token != tyc_token && token != usdc_token {
            panic!("Invalid token: not in allowlist");
        }

        let token_client = soroban_sdk::token::Client::new(&e, &token);
        let contract_address = e.current_contract_address();
        let balance = token_client.balance(&contract_address);

        if balance < amount as i128 {

        if token_client.balance(&contract_address) < amount as i128 {
            panic!("Insufficient contract balance");
        }

        token_client.transfer(&contract_address, &to, &(amount as i128));

        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("Withdraw"), token.clone(), to), amount);
            .publish((Symbol::new(&e, "FundsWithdrawn"), token.clone(), to), amount);
    }

    pub fn get_balance(e: Env, owner: Address, token_id: u128) -> u64 {
        Self::balance_of(&e, owner, token_id)
    }

    /// Get the number of distinct voucher tokens owned by an address
    pub fn owned_token_count(e: Env, owner: Address) -> u32 {
        e.storage()
            .persistent()
            .get(&DataKey::OwnedTokenCount(owner))
            .unwrap_or(0)
    }

    /// Transfer vouchers from one address to another
    pub fn transfer(e: Env, from: Address, to: Address, token_id: u128, amount: u64) {
        from.require_auth();

        let paused: bool = e
            .storage()
            .persistent()
            .get(&DataKey::Paused)
            .unwrap_or(false);
        if paused {
        if e.storage()
            .persistent()
            .get::<DataKey, bool>(&DataKey::Paused)
            .unwrap_or(false)
        {
            panic!("Contract is paused");
        }

        Self::_burn(&e, from.clone(), token_id, amount);
        Self::_mint(&e, to.clone(), token_id, amount);

        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("Transfer"), from, to, token_id), amount);
    }
}

impl TycoonRewardSystem {
    fn _mint(e: &Env, to: Address, token_id: u128, amount: u64) {
        if amount == 0 {
            return;
        }
        let key = DataKey::Balance(to.clone(), token_id);
        let current_balance: u64 = e.storage().persistent().get(&key).unwrap_or(0);

        let new_balance = current_balance
            .checked_add(amount)
            .expect("Balance overflow");

        e.storage().persistent().set(&key, &new_balance);

        if current_balance == 0 {
            let count_key = DataKey::OwnedTokenCount(to.clone());
            let current_count: u32 = e.storage().persistent().get(&count_key).unwrap_or(0);
            e.storage()
                .persistent()
                .set(&count_key, &(current_count + 1));
            let count: u32 = e.storage().persistent().get(&count_key).unwrap_or(0);
            e.storage().persistent().set(&count_key, &(count + 1));
        }

        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("Mint"), to, token_id), amount);
    }

    fn _burn(e: &Env, from: Address, token_id: u128, amount: u64) {
        if amount == 0 {
            return;
        }
        let key = DataKey::Balance(from.clone(), token_id);
        let current_balance: u64 = e.storage().persistent().get(&key).unwrap_or(0);

        if current_balance < amount {
            panic!("Insufficient balance");
        }

        let new_balance = current_balance - amount;
        if new_balance == 0 {
            e.storage().persistent().remove(&key);
        } else {
            e.storage().persistent().set(&key, &new_balance);
        }

        if current_balance > 0 && new_balance == 0 {
            let count_key = DataKey::OwnedTokenCount(from.clone());
            let current_count: u32 = e.storage().persistent().get(&count_key).unwrap_or(0);
            if current_count > 0 {
                let updated_count = current_count - 1;
                if updated_count == 0 {
                    e.storage().persistent().remove(&count_key);
                } else {
                    e.storage().persistent().set(&count_key, &updated_count);
                }
            }

        if new_balance == 0 {
            e.storage().persistent().remove(&key);

            let count_key = DataKey::OwnedTokenCount(from.clone());
            let count: u32 = e.storage().persistent().get(&count_key).unwrap_or(0);
            if count > 0 {
                let updated = count - 1;
                if updated == 0 {
                    e.storage().persistent().remove(&count_key);
                } else {
                    e.storage().persistent().set(&count_key, &updated);
                }
            }
        } else {
            e.storage().persistent().set(&key, &new_balance);
        }

        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("Burn"), from, token_id), amount);
    }

    fn balance_of(e: &Env, owner: Address, token_id: u128) -> u64 {
        let key = DataKey::Balance(owner, token_id);
        e.storage().persistent().get(&key).unwrap_or(0)
        e.storage()
            .persistent()
            .get(&DataKey::Balance(owner, token_id))
            .unwrap_or(0)
    }
}

#[contractimpl]
impl TycoonRewardSystem {
    /// Mint a voucher directly via test helper (bypasses admin check, token_id explicit).
    /// This is a test-only entrypoint; it should never be called in production.
    pub fn test_mint(e: Env, to: Address, token_id: u128, amount: u64) {
        Self::_mint(&e, to, token_id, amount);
    }

    pub fn test_burn(e: Env, from: Address, token_id: u128, amount: u64) {
        Self::_burn(&e, from, token_id, amount);
    }
}

#[cfg(test)]
mod test;

#[cfg(test)]
mod overflow_rounding_tests;

#[cfg(test)]
mod transfer_tests;
        let _ = (tyc_token, usdc_token);

        // Reject withdrawals that would underfund outstanding vouchers
        let liability: u128 = e
            .storage()
            .persistent()
            .get(&DataKey::VoucherLiability)
            .unwrap_or(0);
        let balance = soroban_sdk::token::Client::new(&e, &token).balance(
            &e.current_contract_address(),
        ) as u128;
        if balance.saturating_sub(amount) < liability {
            panic!("Withdrawal would underfund outstanding vouchers");
        }

        soroban_sdk::token::Client::new(&e, &token).transfer(
            &e.current_contract_address(),
            &to,
            &(amount as i128),
        );

        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("Withdraw"), to, token), amount);
    }

    /// Extend the TTL of a persistent voucher key so it survives rent expiry.
    fn _extend_voucher_ttl(e: &Env, key: &DataKey) {
        e.storage().persistent().extend_ttl(key, 100, 1000);
    }

    fn _mint(e: &Env, to: Address, token_id: u128, amount: u128) {
        let key = DataKey::Balance(to.clone(), token_id);
        let current: u128 = e.storage().persistent().get(&key).unwrap_or(0);
        let new_balance = current.checked_add(amount).expect("Balance overflow");
        e.storage().persistent().set(&key, &new_balance);
        Self::_extend_voucher_ttl(e, &key);

        if current == 0 && amount > 0 {
            let count_key = DataKey::OwnedTokenCount(to.clone());
            let count: u128 = e.storage().persistent().get(&count_key).unwrap_or(0);
            let new_count = count.checked_add(1).expect("Owned count overflow");
            e.storage().persistent().set(&count_key, &new_count);
            Self::_extend_voucher_ttl(e, &count_key);
        }
        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("Mint"), to, token_id), amount);
    }

    fn _burn(e: &Env, from: Address, token_id: u128, amount: u128) {
        let key = DataKey::Balance(from.clone(), token_id);
        let current: u128 = e.storage().persistent().get(&key).unwrap_or(0);
        if current < amount {
            panic!("Insufficient balance");
        }
        let new_balance = current - amount;
        if new_balance == 0 {
            e.storage().persistent().remove(&key);
            let count_key = DataKey::OwnedTokenCount(from.clone());
            let owned: u128 = e.storage().persistent().get(&count_key).unwrap_or(0);
            e.storage()
                .persistent()
                .set(&count_key, &owned.saturating_sub(1));
            Self::_extend_voucher_ttl(e, &count_key);
        } else {
            e.storage().persistent().set(&key, &new_balance);
            Self::_extend_voucher_ttl(e, &key);
        }
        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("Burn"), from, token_id), amount);
    }

    fn _transfer(e: &Env, from: Address, to: Address, token_id: u128, amount: u128) {
        Self::_burn(e, from.clone(), token_id, amount);
        Self::_mint(e, to.clone(), token_id, amount);

        #[allow(deprecated)]
        e.events()
            .publish((symbol_short!("Transfer"), from, to, token_id), amount);
    }

    pub fn transfer(e: Env, from: Address, to: Address, token_id: u128, amount: u128) {
        from.require_auth();
        Self::_transfer(&e, from, to, token_id, amount);
    }

    pub fn balance_of(e: Env, owner: Address, token_id: u128) -> u128 {
        e.storage()
            .persistent()
            .get(&DataKey::Balance(owner, token_id))
            .unwrap_or(0)
    }

    pub fn get_voucher_value(e: Env, token_id: u128) -> u128 {
        e.storage()
            .persistent()
            .get(&DataKey::VoucherValue(token_id))
            .unwrap_or(0)
    }

    pub fn get_admin(e: Env) -> Address {
        e.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Not initialized")
    }

    pub fn is_paused(e: Env) -> bool {
        e.storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false)
    }

    pub fn get_state_version(e: Env) -> u32 {
        e.storage()
            .instance()
            .get(&DataKey::StateVersion)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    fn setup() -> (Env, TycoonRewardSystemClient<'static>, Address, Address, Address) {
        let e = Env::default();
        e.mock_all_auths();
        let contract_id = e.register_contract(None, TycoonRewardSystem);
        let client = TycoonRewardSystemClient::new(&e, &contract_id);
        let admin = Address::generate(&e);
        let tyc = Address::generate(&e);
        let usdc = Address::generate(&e);
        client.initialize(&admin, &tyc, &usdc);
        (e, client, admin, tyc, usdc)
    }

    #[test]
    fn admin_and_pause_live_in_instance_storage() {
        let (e, client, admin, _tyc, _usdc) = setup();
        let contract_id = client.address.clone();

        let player = Address::generate(&e);
        let token_id = client.mint_voucher(&admin, &player, &100u128);
        client.transfer(&player, &admin, &token_id, &1u128);

        // Admin must still be readable from instance storage after mint/transfer.
        e.as_contract(&contract_id, || {
            let stored_admin: Address = e
                .storage()
                .instance()
                .get(&DataKey::Admin)
                .expect("admin missing from instance storage");
            assert_eq!(stored_admin, admin);

            let paused: bool = e
                .storage()
                .instance()
                .get(&DataKey::Paused)
                .unwrap_or(true);
            assert!(!paused);
        });

        // Voucher balance stays persistent.
        assert_eq!(client.balance_of(&admin, &token_id), 1u128);
    }

    #[test]
    fn mint_finds_admin_after_move() {
        let (_e, client, admin, _tyc, _usdc) = setup();
        let player = Address::generate(&_e);
        let token_id = client.mint_voucher(&admin, &player, &50u128);
        assert_eq!(client.balance_of(&player, &token_id), 1u128);
        assert_eq!(client.get_admin(), admin);
    }
}
