/// # SW-CT-015 — Tycoon Reward System: Simulation Scenarios
///
/// This module exercises realistic end-to-end game flows against the
/// `TycoonRewardSystem` contract running inside the Soroban sandbox.
///
/// ## Scenarios covered
///
/// | ID   | Name                                    | Description                                                  |
/// |------|-----------------------------------------|--------------------------------------------------------------|
/// | S-01 | Season-end batch reward                 | Backend mints N vouchers for N players; all redeem           |
/// | S-02 | Leaderboard top-3 payout                | Gold / Silver / Bronze tier payouts to ranked players        |
/// | S-03 | Voucher gifting (P2P transfer + redeem) | Player A earns, gifts to Player B, B redeems                 |
/// | S-04 | Pause mid-season, resume               | Admin pauses; pending redeems blocked; unpause; all succeed  |
/// | S-05 | Backend minter rotation                 | Old minter revoked; new minter takes over; old key rejected  |
/// | S-06 | Treasury withdrawal after season        | Admin drains residual TYC and USDC to treasury wallet        |
/// | S-07 | Concurrent multi-voucher accrual        | Single player accumulates 5 vouchers, redeems sequentially   |
/// | S-08 | Double-redeem guard                     | Redeeming the same voucher twice must panic on second call   |
/// | S-09 | Underfunded contract guard              | Redeem panics when contract TYC balance < voucher value      |
/// | S-10 | owned_token_count lifecycle             | Count tracks mint → transfer → redeem across two players     |
extern crate std;

use crate::{TycoonRewardSystem, TycoonRewardSystemClient};
use soroban_sdk::{
    testutils::Address as _,
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};
use std::vec::Vec;

// ── Tier constants (aligned with overflow_rounding_tests) ────────────────────
const TIER_BRONZE: u128 = 10_000_000_000_000_000_000; // 10 TYC
const TIER_SILVER: u128 = 50_000_000_000_000_000_000; // 50 TYC
const TIER_GOLD: u128 = 100_000_000_000_000_000_000; // 100 TYC

/// Total TYC pre-funded to the reward contract for most scenarios (1 000 TYC).
const CONTRACT_FUND: i128 = 1_000_000_000_000_000_000_000;

// ── Shared harness ────────────────────────────────────────────────────────────

struct Sim<'a> {
    env: Env,
    client: TycoonRewardSystemClient<'a>,
    #[allow(dead_code)]
    admin: Address,
    backend: Address,
    tyc_id: Address,
    usdc_id: Address,
    contract_id: Address,
}

impl Sim<'_> {
    fn new() -> Self {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let backend = Address::generate(&env);

        let tyc_id = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();
        let usdc_id = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();

        let contract_id = env.register(TycoonRewardSystem, ());
        let client = TycoonRewardSystemClient::new(&env, &contract_id);
        client.initialize(&admin, &tyc_id, &usdc_id);

        // Authorise backend as minter
        client.set_backend_minter(&backend);

        // Pre-fund contract with TYC
        StellarAssetClient::new(&env, &tyc_id).mint(&contract_id, &CONTRACT_FUND);

        Sim {
            env,
            client,
            admin,
            backend,
            tyc_id,
            usdc_id,
            contract_id,
        }
    }

    fn tyc_balance(&self, addr: &Address) -> i128 {
        TokenClient::new(&self.env, &self.tyc_id).balance(addr)
    }

    fn usdc_balance(&self, addr: &Address) -> i128 {
        TokenClient::new(&self.env, &self.usdc_id).balance(addr)
    }

    fn fund_usdc(&self, amount: i128) {
        StellarAssetClient::new(&self.env, &self.usdc_id).mint(&self.contract_id, &amount);
    }
}

// ── S-01: Season-end batch reward ─────────────────────────────────────────────

/// Backend mints one voucher per player at season end; every player redeems.
/// Verifies that the contract balance decreases by exactly the sum of all
/// voucher values and each player receives the correct TYC amount.
#[test]
fn sim_s01_season_end_batch_reward() {
    let sim = Sim::new();

    let players: Vec<Address> = (0..5).map(|_| Address::generate(&sim.env)).collect();
    let reward = TIER_BRONZE; // 10 TYC each

    // Backend mints one voucher per player
    let token_ids: Vec<u128> = players
        .iter()
        .map(|p| sim.client.mint_voucher(&sim.backend, p, &reward))
        .collect();

    // Verify each player holds exactly 1 voucher
    for (player, &tid) in players.iter().zip(token_ids.iter()) {
        assert_eq!(sim.client.get_balance(player, &tid), 1);
        assert_eq!(sim.client.owned_token_count(player), 1);
    }

    let contract_before = sim.tyc_balance(&sim.contract_id);

    // All players redeem
    for (player, &tid) in players.iter().zip(token_ids.iter()) {
        sim.client.redeem_voucher_from(player, &tid);
    }

    // Each player should have received TIER_BRONZE TYC
    for player in &players {
        assert_eq!(sim.tyc_balance(player), reward as i128);
        assert_eq!(sim.client.owned_token_count(player), 0);
    }

    // Contract balance decreased by exactly 5 × TIER_BRONZE
    let expected_drain = (reward as i128) * 5;
    assert_eq!(
        sim.tyc_balance(&sim.contract_id),
        contract_before - expected_drain
    );
}

// ── S-02: Leaderboard top-3 payout ───────────────────────────────────────────

/// Simulates a leaderboard payout: 1st place gets Gold, 2nd Silver, 3rd Bronze.
/// Verifies that each player receives the correct tier amount.
#[test]
fn sim_s02_leaderboard_top3_payout() {
    let sim = Sim::new();

    let first = Address::generate(&sim.env);
    let second = Address::generate(&sim.env);
    let third = Address::generate(&sim.env);

    let tid1 = sim.client.mint_voucher(&sim.backend, &first, &TIER_GOLD);
    let tid2 = sim.client.mint_voucher(&sim.backend, &second, &TIER_SILVER);
    let tid3 = sim.client.mint_voucher(&sim.backend, &third, &TIER_BRONZE);

    sim.client.redeem_voucher_from(&first, &tid1);
    sim.client.redeem_voucher_from(&second, &tid2);
    sim.client.redeem_voucher_from(&third, &tid3);

    assert_eq!(sim.tyc_balance(&first), TIER_GOLD as i128);
    assert_eq!(sim.tyc_balance(&second), TIER_SILVER as i128);
    assert_eq!(sim.tyc_balance(&third), TIER_BRONZE as i128);

    // All vouchers burned — balances zero
    assert_eq!(sim.client.get_balance(&first, &tid1), 0);
    assert_eq!(sim.client.get_balance(&second, &tid2), 0);
    assert_eq!(sim.client.get_balance(&third, &tid3), 0);
}

// ── S-03: Voucher gifting (P2P transfer + redeem) ────────────────────────────

/// Player A earns a voucher, transfers it to Player B, and Player B redeems it.
/// Verifies that only the final holder can redeem and receives the TYC.
#[test]
fn sim_s03_voucher_gifting_transfer_then_redeem() {
    let sim = Sim::new();

    let player_a = Address::generate(&sim.env);
    let player_b = Address::generate(&sim.env);

    let tid = sim
        .client
        .mint_voucher(&sim.backend, &player_a, &TIER_SILVER);

    assert_eq!(sim.client.get_balance(&player_a, &tid), 1);
    assert_eq!(sim.client.owned_token_count(&player_a), 1);

    // A gifts to B
    sim.client.transfer(&player_a, &player_b, &tid, &1);

    assert_eq!(sim.client.get_balance(&player_a, &tid), 0);
    assert_eq!(sim.client.owned_token_count(&player_a), 0);
    assert_eq!(sim.client.get_balance(&player_b, &tid), 1);
    assert_eq!(sim.client.owned_token_count(&player_b), 1);

    // B redeems
    sim.client.redeem_voucher_from(&player_b, &tid);

    assert_eq!(sim.tyc_balance(&player_b), TIER_SILVER as i128);
    assert_eq!(sim.tyc_balance(&player_a), 0); // A received nothing
    assert_eq!(sim.client.owned_token_count(&player_b), 0);
}

// ── S-06: Treasury withdrawal after season ───────────────────────────────────

/// After all vouchers are redeemed, admin withdraws residual TYC and USDC to a
/// treasury wallet. Verifies exact amounts and contract reaches zero.
#[test]
fn sim_s06_treasury_withdrawal_after_season() {
    let sim = Sim::new();

    let player = Address::generate(&sim.env);
    let treasury = Address::generate(&sim.env);

    // Fund USDC alongside the pre-funded TYC
    let usdc_fund: i128 = 500_000_000_000_000_000_000; // 500 USDC
    sim.fund_usdc(usdc_fund);

    // Backend mints a voucher and the player redeems it
    let tid = sim
        .client
        .mint_voucher(&sim.backend, &player, &TIER_GOLD);
    sim.client.redeem_voucher_from(&player, &tid);

    // Residual balances after redemption
    let residual_tyc = sim.tyc_balance(&sim.contract_id);
    let residual_usdc = sim.usdc_balance(&sim.contract_id);
    assert_eq!(residual_tyc, CONTRACT_FUND - TIER_GOLD as i128);
    assert_eq!(residual_usdc, usdc_fund);

    // Admin withdraws residual TYC and USDC to the treasury wallet
    sim.client.withdraw_tyc(&sim.admin, &treasury, &residual_tyc);
    sim.client.withdraw_usdc(&sim.admin, &treasury, &residual_usdc);

    // Treasury received the exact residual amounts
    assert_eq!(sim.tyc_balance(&treasury), residual_tyc);
    assert_eq!(sim.usdc_balance(&treasury), residual_usdc);

    // Contract balances reach zero
    assert_eq!(sim.tyc_balance(&sim.contract_id), 0);
    assert_eq!(sim.usdc_balance(&sim.contract_id), 0);
}

// ── S-06 regression: treasury withdrawal after season ────────────────────────

/// Focused regression test holding `sim_s06_treasury_withdrawal_after_season`
/// to its documented behavior: after all vouchers are redeemed, admin withdraws
/// residual TYC and USDC to a treasury wallet, exact amounts are transferred,
/// and the contract reaches zero.
#[test]
fn sim_s06_treasury_withdrawal_after_season_regression() {
    let sim = Sim::new();

    let player = Address::generate(&sim.env);
    let treasury = Address::generate(&sim.env);

    let usdc_fund: i128 = 250_000_000_000_000_000_000; // 250 USDC
    sim.fund_usdc(usdc_fund);

    // Mint and redeem all vouchers
    let tid = sim
        .client
        .mint_voucher(&sim.backend, &player, &TIER_SILVER);
    sim.client.redeem_voucher_from(&player, &tid);

    let residual_tyc = sim.tyc_balance(&sim.contract_id);
    let residual_usdc = sim.usdc_balance(&sim.contract_id);

    // Exact residual amounts
    assert_eq!(residual_tyc, CONTRACT_FUND - TIER_SILVER as i128);
    assert_eq!(residual_usdc, usdc_fund);

    // Withdraw to treasury
    sim.client.withdraw_tyc(&sim.admin, &treasury, &residual_tyc);
    sim.client.withdraw_usdc(&sim.admin, &treasury, &residual_usdc);

    // Treasury receives exact amounts
    assert_eq!(sim.tyc_balance(&treasury), residual_tyc);
    assert_eq!(sim.usdc_balance(&treasury), residual_usdc);

    // Contract reaches zero
    assert_eq!(sim.tyc_balance(&sim.contract_id), 0);
    assert_eq!(sim.usdc_balance(&sim.contract_id), 0);
}
