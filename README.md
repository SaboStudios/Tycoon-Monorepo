# Tycoon Monorepo

Tycoon is a Monorepo containing the frontend (Next.js 16 / React 19), backend
(NestJS 11), shop-api (NestJS purchases source of truth), and Soroban contract
scaffolding. NEAR wallet is the only supported chain UI per ADR-003 until Stellar
is gated ready.

## Visual regression (Chromatic)

Chromatic baselines cover the wallet, join, and shop stories. Stories for these
surfaces must use deterministic props and mocks so snapshots stay stable across
runs.

### Configuration

- The Chromatic project token is provided via the `CHROMATIC_PROJECT_TOKEN`
  environment variable / CI secret. Never commit the token to the repository.
- Chromatic runs as part of the frontend CI workflow on pull requests and on the
  main branch.

### Baseline approval workflow

1. Open the Chromatic build linked from the pull request checks.
2. Review each visual diff for the wallet, join, and shop stories.
3. Accept changes that are intentional; reject (or fix the story) when the diff
   is unintended.
4. Accepted changes become the new baseline for subsequent builds.

See `frontend/docs/CHROMATIC_BASELINES.md` for the authoritative baseline
guidance.

## Contributor gates

| Gate | What it enforces | Docs |
|---|---|---|
| PR compliance | A CHANGELOG entry per touched package; PR description follows the template | [CONTRIBUTING.md → Changelog and PR template](CONTRIBUTING.md#changelog-and-pr-template) |
| Bundle budget | Shared, per-route and total client JS limits; regression vs baseline; no MSW in client chunks | [`frontend/BUNDLE_BUDGET.md`](frontend/BUNDLE_BUDGET.md) |
| Analytics allowlist + consent | Unknown analytics providers fail `next build`; telemetry only after consent; PII scrubbed | [`frontend/docs/SW-FE-1761-analytics-allowlist-consent.md`](frontend/docs/SW-FE-1761-analytics-allowlist-consent.md) |
| Farcaster manifest | `/.well-known/farcaster.json` is 404 unless a domain-bound association is configured | [`frontend/docs/SW-FE-1760-farcaster-manifest.md`](frontend/docs/SW-FE-1760-farcaster-manifest.md) |

Report security issues privately as described in [SECURITY.md](SECURITY.md).

## Handsoff notes

<!-- handsoff-issue-1775 -->
- #1775: Offline route resilience SW-FE-743 mid-game

<!-- handsoff-issue-1738 -->
- #1738: Waiting room seats tokens stake status host controls

<!-- handsoff-issue-1889 -->
- #1889: backend: admin ledger controller/service pair has no spec despite being the reconciliation read path

<!-- handsoff-issue-2243 -->
- #2243: Hold sim_01_treasury_invariant_deposit_escrow_release in contract/contracts/tycoon-game/src/simulation_scenarios.rs to its documented behavior

<!-- handsoff-issue-2244 -->
- #2244: Hold sim_02_treasury_invariant_after_partial_withdrawal in contract/contracts/tycoon-game/src/simulation_scenarios.rs to its documented behavior

<!-- handsoff-issue-2245 -->
- #2245: Hold sim_09_withdraw_all_empties_balance in contract/contracts/tycoon-game/src/simulation_scenarios.rs to its documented behavior

<!-- handsoff-issue-2246 -->
- #2246: Hold sim_10_withdraw_zero_is_noop in contract/contracts/tycoon-game/src/simulation_scenarios.rs to its documented behavior

<!-- handsoff-issue-2252 -->
- #2252: Hold initialize in contract/contracts/tycoon-collectibles/src/lib.rs to its documented behavior

<!-- handsoff-issue-2253 -->
- #2253: Hold migrate in contract/contracts/tycoon-collectibles/src/lib.rs to its documented behavior

<!-- handsoff-issue-2254 -->
- #2254: Hold init_shop in contract/contracts/tycoon-collectibles/src/lib.rs to its documented behavior

<!-- handsoff-issue-2255 -->
- #2255: Hold stock_shop in contract/contracts/tycoon-collectibles/src/lib.rs to its documented behavior

<!-- handsoff-issue-2247 -->
- #2247: Hold sim_14_all_cash_tiers_set_and_retrieved_independently in contract/contracts/tycoon-game/src/simulation_scenarios.rs to its documented behavior

<!-- handsoff-issue-2212 -->
- #2212: Hold withdraw_funds in contract/contracts/tycoon-reward-system/src/lib.rs to its documented behavior

<!-- handsoff-issue-2248 -->
- #2248: Hold sim_15_partial_usdc_withdrawal_leaves_correct_residual in contract/contracts/tycoon-game/src/simulation_scenarios.rs to its documented behavior

<!-- handsoff-issue-2256 -->
- #2256: Hold restock_collectible in contract/contracts/tycoon-collectibles/src/lib.rs to its documented behavior

<!-- handsoff-issue-2257 -->
- #2257: Hold update_collectible_prices in contract/contracts/tycoon-collectibles/src/lib.rs to its documented behavior

<!-- handsoff-issue-2258 -->
- #2258: Hold set_collectible_for_sale in contract/contracts/tycoon-collectibles/src/lib.rs to its documented behavior

<!-- handsoff-issue-2210 -->
- #2210: Hold set_fee_config in contract/contracts/tycoon-collectibles/src/lib.rs to its documented behavior

<!-- handsoff-issue-2271 -->
- #2271: Hold set_backend_minter in contract/contracts/tycoon-reward-system/src/lib.rs to its documented behavior

<!-- handsoff-issue-2272 -->
- #2272: Hold clear_backend_minter in contract/contracts/tycoon-reward-system/src/lib.rs to its documented behavior

<!-- handsoff-issue-2276 -->
- #2276: Hold only_admin_can_add_boost in contract/contracts/tycoon-boost-system/src/security_review_tests.rs to its documented behavior

<!-- handsoff-issue-2277 -->
- #2277: Hold only_admin_can_clear_boosts in contract/contracts/tycoon-boost-system/src/security_review_tests.rs to its documented behavior

<!-- handsoff-issue-2278 -->
- #2278: Hold only_admin_can_grant_boost in contract/contracts/tycoon-boost-system/src/security_review_tests.rs to its documented behavior

<!-- handsoff-issue-2282 -->
- #2282: Hold setup_contract in contract/contracts/tycoon-main-game/src/test.rs to its documented behavior

<!-- handsoff-issue-2286 -->
- #2286: Hold migrate in contract/contracts/tycoon-main-game/src/lib.rs to its documented behavior
